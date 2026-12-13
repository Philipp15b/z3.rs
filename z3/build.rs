use std::env;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(z3_5_4_0)");
    println!("cargo:rerun-if-env-changed=DEP_Z3_VERSION");
    let version = env::var("DEP_Z3_VERSION").unwrap_or_default();
    let mut parts = version.split('.').map(|s| s.parse::<u32>());
    match (parts.next(), parts.next()) {
        (Some(Ok(major)), Some(Ok(minor))) => {
            if (major, minor) >= (5, 4) {
                println!("cargo:rustc-cfg=z3_5_4_0");
            }
        }
        _ => println!("cargo:warning=Unknown Z3 version, assuming Z3 < 5.4.0"),
    }
}
