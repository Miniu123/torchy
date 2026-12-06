use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::Path;

/// File with the Microsoft (Entra) client ID, built into the binary so it does
/// not have to be typed into Settings. The file is git-ignored and never lands
/// in the repository: everyone who builds Torchy uses their own registration.
const CLIENT_ID_FILE: &str = "ms-client-id.txt";

fn is_guid(id: &str) -> bool {
    let parts: Vec<&str> = id.split('-').collect();
    parts.len() == 5
        && parts.iter().zip([8, 4, 4, 4, 12]).all(|(p, n)| p.len() == n && p.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Client ID from `TORCHY_MS_CLIENT_ID` (wins) or from the file.
fn client_id() -> Option<String> {
    let raw = match std::env::var("TORCHY_MS_CLIENT_ID") {
        Ok(v) => v,
        Err(_) if Path::new(CLIENT_ID_FILE).is_file() => std::fs::read_to_string(CLIENT_ID_FILE).expect("read ms-client-id.txt"),
        Err(_) => return None,
    };
    // First non-empty line that is not a comment.
    let id = raw.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#')).unwrap_or("").to_string();
    if is_guid(&id) {
        Some(id)
    } else {
        println!("cargo:warning=client ID z {CLIENT_ID_FILE} / TORCHY_MS_CLIENT_ID nie jest poprawnym GUID, pomijam.");
        None
    }
}

/// Random bytes from the std hasher's per-process random seed (no extra crates).
fn random_key(len: usize) -> Vec<u8> {
    let state = RandomState::new();
    let mut out = Vec::with_capacity(len + 8);
    let mut i = 0u64;
    while out.len() < len {
        let mut h = state.build_hasher();
        h.write_u64(i);
        out.extend_from_slice(&h.finish().to_le_bytes());
        i += 1;
    }
    out.truncate(len);
    out
}

/// Embeds the Torchy Client mod (built from `../mod`) for "Tryb Torchy".
/// Without a built jar the launcher still builds; Tryb Torchy then says the
/// mod is missing. Build it with `cd mod && ./gradlew build`.
fn embed_torchy_mod() {
    println!("cargo:rerun-if-changed=../mod/build/libs");
    println!("cargo:rerun-if-changed=../mod/gradle.properties");
    let props = std::fs::read_to_string("../mod/gradle.properties").unwrap_or_default();
    let prop = |key: &str| {
        props
            .lines()
            .filter_map(|l| l.split_once('='))
            .find(|(k, _)| k.trim() == key)
            .map(|(_, v)| v.trim().to_string())
            .unwrap_or_default()
    };
    let (version, minecraft) = (prop("version"), prop("minecraft_version"));
    let out = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("torchy-client.jar");
    let jar = Path::new("../mod/build/libs").join(format!("torchy-client-{version}.jar"));
    let embedded = !version.is_empty() && jar.is_file();
    if embedded {
        std::fs::copy(&jar, &out).expect("copy torchy-client.jar");
    } else {
        std::fs::write(&out, b"").expect("write empty torchy-client.jar");
        println!("cargo:warning=Brak moda Torchy Client ({}). Zbuduj go: cd mod && ./gradlew build", jar.display());
    }
    println!("cargo:rustc-env=TORCHY_MOD_VERSION={}", if embedded { version.as_str() } else { "" });
    println!("cargo:rustc-env=TORCHY_MOD_MC={minecraft}");
}

fn main() {
    embed_torchy_mod();
    println!("cargo:rerun-if-changed={CLIENT_ID_FILE}");
    println!("cargo:rerun-if-env-changed=TORCHY_MS_CLIENT_ID");

    // The ID is stored XOR-ed with a key that is new for every build, so it is
    // not a readable string in the binary. This only stops casual copying (for
    // example with `strings`): Microsoft's sign-in page shows the ID in its
    // address anyway, and it is not a secret. Security comes from PKCE.
    let (data, key) = match client_id() {
        Some(id) => {
            let key = random_key(id.len());
            (id.bytes().zip(&key).map(|(b, k)| b ^ k).collect::<Vec<u8>>(), key)
        }
        None => (Vec::new(), Vec::new()),
    };
    let out = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("builtin_client_id.rs");
    std::fs::write(
        out,
        format!("pub const DATA: &[u8] = &{data:?};\npub const KEY: &[u8] = &{key:?};\n"),
    )
    .expect("write builtin_client_id.rs");

    tauri_build::build()
}
