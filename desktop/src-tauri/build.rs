use std::path::PathBuf;

fn emit_build_default(name: &str) -> Option<String> {
    println!("cargo:rerun-if-env-changed={name}");
    let raw = std::env::var(name).ok()?;
    let value = raw.trim();
    if value.is_empty() {
        return None;
    }
    if value.len() > 512 || value.chars().any(char::is_control) {
        panic!("{name} contains control characters or is too long");
    }
    Some(value.to_string())
}

fn option_literal(value: Option<&str>) -> String {
    match value {
        Some(value) => format!("Some({value:?})"),
        None => "None".into(),
    }
}

fn main() {
    // Build-time Google OAuth defaults. The client ID is public; the client
    // secret comes only from the CI secret/environment and is never logged or
    // written into the repository. A generated source file in OUT_DIR keeps
    // the secret out of Cargo's printed build directives.
    let client_id = emit_build_default("LEKHOK_GOOGLE_CLIENT_ID");
    let client_secret = emit_build_default("LEKHOK_GOOGLE_CLIENT_SECRET");
    let out_dir = PathBuf::from(
        std::env::var_os("OUT_DIR").expect("Cargo always sets OUT_DIR for build scripts"),
    );
    let generated = format!(
        "pub(super) const BUILD_GOOGLE_CLIENT_ID: Option<&str> = {};\n\
         pub(super) const BUILD_GOOGLE_CLIENT_SECRET: Option<&str> = {};\n",
        option_literal(client_id.as_deref()),
        option_literal(client_secret.as_deref()),
    );
    std::fs::write(out_dir.join("google_oauth_defaults.rs"), generated)
        .expect("could not write generated Google OAuth defaults");
    tauri_build::build()
}
