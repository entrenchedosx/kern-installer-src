//! Embed `requireAdministrator` so UAC runs on launch; kargo `.tar.gz` unpack creates symlinks (needs privilege on stock Windows).

use std::env;
use std::path::PathBuf;

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
        let win_manifest = manifest_dir.join("windows/kern-portable.manifest");
        println!("cargo:rerun-if-changed={}", win_manifest.display());
        let mut res = winres::WindowsResource::new();
        res.set_manifest_file(
            win_manifest
                .to_str()
                .expect("windows/kern-portable.manifest path must be valid UTF-8"),
        );
        res.compile().expect("embed Windows manifest (winres)");
    }
}
