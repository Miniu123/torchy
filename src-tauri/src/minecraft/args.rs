//! Building the JVM + game command line from a prepared version.

use std::collections::HashMap;

use super::install::PreparedVersion;
use super::manifest::ArgValue;
use super::rules::{is_allowed, RuleEnv};

/// Identity passed to the game. Comes from a verified Minecraft session.
pub struct LaunchIdentity<'a> {
    pub player_name: &'a str,
    pub uuid: &'a str,
    pub access_token: &'a str,
    pub xuid: &'a str,
    pub client_id: &'a str,
    /// "msa" for the Microsoft account, "legacy" for an offline alt.
    pub user_type: &'a str,
}

#[derive(Clone)]
pub struct LaunchOptions {
    pub memory_min_mb: u32,
    pub memory_max_mb: u32,
    /// Already validated by [`crate::config::parse_jvm_args`].
    pub extra_jvm_args: Vec<String>,
    /// Game window size (`--width/--height`), validated by the profile.
    pub resolution: Option<(u32, u32)>,
}

pub fn classpath_separator() -> &'static str {
    if cfg!(target_os = "windows") {
        ";"
    } else {
        ":"
    }
}

/// Replace `${name}` placeholders. Unknown placeholders are left untouched.
pub fn substitute(input: &str, vars: &HashMap<&str, String>) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find('}') {
            Some(end) => {
                let key = &after[..end];
                match vars.get(key) {
                    Some(v) => out.push_str(v),
                    None => {
                        out.push_str("${");
                        out.push_str(key);
                        out.push('}');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

fn expand(values: &[ArgValue], env: &RuleEnv, vars: &HashMap<&str, String>) -> Vec<String> {
    let mut out = Vec::new();
    for v in values {
        match v {
            ArgValue::Plain(s) => out.push(substitute(s, vars)),
            ArgValue::Conditional { rules, value } => {
                if is_allowed(Some(rules), env) {
                    for s in value.clone().into_vec() {
                        out.push(substitute(&s, vars));
                    }
                }
            }
        }
    }
    out
}

/// Returns the full argument list (without the java executable).
pub fn build_args(p: &PreparedVersion, id: &LaunchIdentity<'_>, opts: &LaunchOptions) -> Vec<String> {
    // Features are off (demo, quick play) except a custom window size.
    let mut env = RuleEnv::current();
    if opts.resolution.is_some() {
        env.features.insert("has_custom_resolution".into(), true);
    }
    let sep = classpath_separator();
    let classpath = p
        .classpath
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(sep);

    let mut vars: HashMap<&str, String> = HashMap::new();
    vars.insert("auth_player_name", id.player_name.to_string());
    vars.insert("version_name", p.version.id.clone());
    vars.insert("game_directory", p.game_dir.to_string_lossy().into_owned());
    vars.insert("assets_root", p.assets_root.to_string_lossy().into_owned());
    vars.insert("game_assets", p.game_assets_dir.to_string_lossy().into_owned());
    vars.insert("assets_index_name", p.assets_index_name.clone());
    vars.insert("auth_uuid", id.uuid.to_string());
    vars.insert("auth_access_token", id.access_token.to_string());
    vars.insert("auth_session", format!("token:{}:{}", id.access_token, id.uuid));
    vars.insert("auth_xuid", id.xuid.to_string());
    vars.insert("clientid", id.client_id.to_string());
    vars.insert("user_type", id.user_type.to_string());
    vars.insert("user_properties", "{}".to_string());
    vars.insert("version_type", p.version.kind.clone());
    vars.insert("natives_directory", p.natives_dir.to_string_lossy().into_owned());
    vars.insert("launcher_name", "torchy".to_string());
    vars.insert("launcher_version", env!("CARGO_PKG_VERSION").to_string());
    vars.insert("classpath", classpath);
    vars.insert("classpath_separator", sep.to_string());
    vars.insert("library_directory", p.libraries_dir.to_string_lossy().into_owned());
    if let Some((w, h)) = opts.resolution {
        vars.insert("resolution_width", w.to_string());
        vars.insert("resolution_height", h.to_string());
    }

    let mut args = vec![format!("-Xms{}M", opts.memory_min_mb), format!("-Xmx{}M", opts.memory_max_mb)];
    args.extend(opts.extra_jvm_args.iter().cloned());

    match &p.version.arguments {
        Some(a) if !a.jvm.is_empty() => args.extend(expand(&a.jvm, &env, &vars)),
        _ => {
            // Pre-1.13 versions have no JVM argument list.
            if env.os == "osx" {
                args.push("-XstartOnFirstThread".into());
            }
            args.push(substitute("-Djava.library.path=${natives_directory}", &vars));
            args.push("-cp".into());
            args.push(vars["classpath"].clone());
        }
    }
    if let Some(log) = &p.logging_arg {
        args.push(log.clone());
    }
    args.push(p.version.main_class.clone());

    match (&p.version.arguments, &p.version.minecraft_arguments) {
        (Some(a), _) if !a.game.is_empty() => args.extend(expand(&a.game, &env, &vars)),
        (_, Some(legacy)) => {
            args.extend(legacy.split_whitespace().map(|s| substitute(s, &vars)));
            // Old versions have no rule for the window size; the flags still work.
            if let Some((w, h)) = opts.resolution {
                args.extend(["--width".into(), w.to_string(), "--height".into(), h.to_string()]);
            }
        }
        _ => {}
    }
    args
}

/// Copy of `args` safe to show/log: the access token is replaced.
pub fn redact(args: &[String], secret: &str) -> Vec<String> {
    args.iter().map(|a| redact_str(a, secret)).collect()
}

pub fn redact_str(s: &str, secret: &str) -> String {
    if secret.len() >= 8 && s.contains(secret) {
        s.replace(secret, "[UKRYTO]")
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minecraft::manifest::VersionJson;
    use std::path::PathBuf;

    #[test]
    fn substitution() {
        let mut v = HashMap::new();
        v.insert("a", "1".to_string());
        assert_eq!(substitute("x${a}y${b}z", &v), "x1y${b}z");
        assert_eq!(substitute("${a", &v), "${a");
        assert_eq!(substitute("plain", &v), "plain");
    }

    fn prepared(json: &str) -> PreparedVersion {
        let version: VersionJson = serde_json::from_str(json).unwrap();
        PreparedVersion {
            version,
            game_dir: PathBuf::from("/g"),
            libraries_dir: PathBuf::from("/g/libraries"),
            classpath: vec![PathBuf::from("/g/libraries/a.jar"), PathBuf::from("/g/versions/x/x.jar")],
            natives_dir: PathBuf::from("/g/versions/x/natives"),
            assets_root: PathBuf::from("/g/assets"),
            assets_index_name: "19".into(),
            game_assets_dir: PathBuf::from("/g/assets/virtual/legacy"),
            java: PathBuf::from("/java"),
            logging_arg: Some("-Dlog4j.configurationFile=/g/assets/log_configs/client.xml".into()),
        }
    }

    const MODERN: &str = r#"{
        "id":"1.21.4","type":"release","mainClass":"net.minecraft.client.main.Main",
        "arguments":{"game":["--username","${auth_player_name}","--accessToken","${auth_access_token}",
                             {"rules":[{"action":"allow","features":{"is_demo_user":true}}],"value":"--demo"},
                             {"rules":[{"action":"allow","features":{"has_custom_resolution":true}}],"value":["--width","${resolution_width}","--height","${resolution_height}"]}],
                     "jvm":["-Djava.library.path=${natives_directory}","-cp","${classpath}"]},
        "assetIndex":{"id":"19","sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://piston-meta.mojang.com/x.json"},
        "downloads":{"client":{"sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://piston-data.mojang.com/c.jar"}}
    }"#;

    #[test]
    fn modern_args() {
        let p = prepared(MODERN);
        let id = LaunchIdentity { player_name: "Steve", uuid: "u", access_token: "SECRET-TOKEN-123", xuid: "0", client_id: "", user_type: "msa" };
        let opts = LaunchOptions { memory_min_mb: 512, memory_max_mb: 2048, extra_jvm_args: vec!["-XX:+UseG1GC".into()], resolution: None };
        let args = build_args(&p, &id, &opts);
        assert_eq!(&args[..3], &["-Xms512M", "-Xmx2048M", "-XX:+UseG1GC"]);
        assert!(args.contains(&"-Djava.library.path=/g/versions/x/natives".to_string()));
        let main = args.iter().position(|a| a == "net.minecraft.client.main.Main").unwrap();
        assert!(args[main - 1].starts_with("-Dlog4j"));
        assert!(args.contains(&"Steve".to_string()));
        assert!(!args.contains(&"--demo".to_string()), "demo feature must be off");
        assert!(!args.contains(&"--width".to_string()), "no window size by default");
        let sized = build_args(&p, &id, &LaunchOptions { resolution: Some((1280, 720)), ..opts.clone() });
        let w = sized.iter().position(|a| a == "--width").unwrap();
        assert_eq!(&sized[w..w + 4], &["--width", "1280", "--height", "720"]);
        assert!(!sized.contains(&"--demo".to_string()));

        let shown = redact(&args, id.access_token);
        assert!(!shown.iter().any(|a| a.contains("SECRET-TOKEN-123")));
        assert!(shown.contains(&"[UKRYTO]".to_string()));
    }

    #[test]
    fn legacy_args() {
        let p = prepared(r#"{
            "id":"1.8.9","type":"release","mainClass":"net.minecraft.client.main.Main",
            "minecraftArguments":"--username ${auth_player_name} --session ${auth_session} --assetsDir ${game_assets}",
            "assetIndex":{"id":"1.8","sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://piston-meta.mojang.com/x.json"},
            "downloads":{"client":{"sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://piston-data.mojang.com/c.jar"}}
        }"#);
        let id = LaunchIdentity { player_name: "Alex", uuid: "uuid1", access_token: "TOKENTOKEN", xuid: "0", client_id: "", user_type: "msa" };
        let opts = LaunchOptions { memory_min_mb: 512, memory_max_mb: 1024, extra_jvm_args: vec![], resolution: Some((854, 480)) };
        let args = build_args(&p, &id, &opts);
        assert!(args.contains(&"-cp".to_string()));
        assert!(args.ends_with(&["--width".into(), "854".into(), "--height".into(), "480".into()]));
        assert!(args.contains(&"token:TOKENTOKEN:uuid1".to_string()));
        assert!(args.contains(&"/g/assets/virtual/legacy".to_string()));
    }
}
