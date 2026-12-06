//! Evaluation of Mojang "rules" (OS / architecture / features) used in
//! libraries and arguments.

use std::collections::HashMap;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Allow,
    Disallow,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    pub action: Action,
    #[serde(default)]
    pub os: Option<OsRule>,
    #[serde(default)]
    pub features: Option<HashMap<String, bool>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OsRule {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RuleEnv {
    /// `windows`, `osx` or `linux` (Mojang naming).
    pub os: &'static str,
    /// `x86`, `x86_64`, `arm64`, `arm32`.
    pub arch: &'static str,
    pub features: HashMap<String, bool>,
}

impl RuleEnv {
    pub fn current() -> Self {
        RuleEnv { os: current_os(), arch: current_arch(), features: HashMap::new() }
    }

    /// `64` / `32` for legacy `natives-windows-${arch}` classifiers.
    pub fn arch_bits(&self) -> &'static str {
        match self.arch {
            "x86" | "arm32" => "32",
            _ => "64",
        }
    }
}

pub fn current_os() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

pub fn current_arch() -> &'static str {
    if cfg!(target_arch = "x86") {
        "x86"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "arm") {
        "arm32"
    } else {
        "x86_64"
    }
}

fn rule_matches(rule: &Rule, env: &RuleEnv) -> bool {
    if let Some(os) = &rule.os {
        if let Some(name) = &os.name {
            if name != env.os {
                return false;
            }
        }
        if let Some(arch) = &os.arch {
            let matches = match arch.as_str() {
                "x86" => env.arch == "x86",
                "arm64" | "aarch64" => env.arch == "arm64",
                "x86_64" | "amd64" => env.arch == "x86_64",
                other => other == env.arch,
            };
            if !matches {
                return false;
            }
        }
        // OS version constraints are regexes over the OS release string.
        // We do not evaluate them; a rule that depends on one never matches.
        // In vanilla manifests this only affects cosmetic JVM flags.
        if os.version.is_some() {
            return false;
        }
    }
    if let Some(features) = &rule.features {
        for (name, wanted) in features {
            if env.features.get(name).copied().unwrap_or(false) != *wanted {
                return false;
            }
        }
    }
    true
}

/// Mojang semantics: no rules → allowed; otherwise start disallowed and let
/// the last matching rule decide.
pub fn is_allowed(rules: Option<&[Rule]>, env: &RuleEnv) -> bool {
    let Some(rules) = rules.filter(|r| !r.is_empty()) else {
        return true;
    };
    let mut allowed = false;
    for rule in rules {
        if rule_matches(rule, env) {
            allowed = rule.action == Action::Allow;
        }
    }
    allowed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(os: &'static str, arch: &'static str) -> RuleEnv {
        RuleEnv { os, arch, features: HashMap::new() }
    }

    fn rules(json: &str) -> Vec<Rule> {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn no_rules_allowed() {
        assert!(is_allowed(None, &env("linux", "x86_64")));
    }

    #[test]
    fn os_allow() {
        let r = rules(r#"[{"action":"allow","os":{"name":"osx"}}]"#);
        assert!(is_allowed(Some(&r), &env("osx", "arm64")));
        assert!(!is_allowed(Some(&r), &env("linux", "x86_64")));
    }

    #[test]
    fn allow_all_but_osx() {
        let r = rules(r#"[{"action":"allow"},{"action":"disallow","os":{"name":"osx"}}]"#);
        assert!(is_allowed(Some(&r), &env("windows", "x86_64")));
        assert!(!is_allowed(Some(&r), &env("osx", "x86_64")));
    }

    #[test]
    fn arch_rules() {
        let r = rules(r#"[{"action":"allow","os":{"name":"osx","arch":"arm64"}}]"#);
        assert!(is_allowed(Some(&r), &env("osx", "arm64")));
        assert!(!is_allowed(Some(&r), &env("osx", "x86_64")));
        let r = rules(r#"[{"action":"allow","os":{"arch":"x86"}}]"#);
        assert!(!is_allowed(Some(&r), &env("windows", "x86_64")));
    }

    #[test]
    fn features_default_false() {
        let r = rules(r#"[{"action":"allow","features":{"is_demo_user":true}}]"#);
        let mut e = env("linux", "x86_64");
        assert!(!is_allowed(Some(&r), &e));
        e.features.insert("is_demo_user".into(), true);
        assert!(is_allowed(Some(&r), &e));
    }

    #[test]
    fn version_regex_never_matches() {
        let r = rules(r#"[{"action":"allow","os":{"name":"windows","version":"^10\\."}}]"#);
        assert!(!is_allowed(Some(&r), &env("windows", "x86_64")));
    }
}
