use std::{env, fs, path::PathBuf};

fn main() {
    embuild::espidf::sysenv::output();
    println!("cargo:rerun-if-env-changed=MOONLIGHT_WIFI_CONFIG");
    println!("cargo:rerun-if-env-changed=MOONLIGHT_SLEEP_BMP");

    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"))
        .canonicalize()
        .expect("canonicalize manifest directory");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    copy_private_input(
        "MOONLIGHT_WIFI_CONFIG",
        &manifest,
        &out_dir.join("wifi-config.txt"),
    );
    copy_private_sleep_image(&manifest, &out_dir.join("sleep-image.bmp"));
}

fn copy_private_input(name: &str, manifest: &std::path::Path, destination: &std::path::Path) {
    let contents = env::var_os(name).map_or_else(Vec::new, |value| {
        let path = PathBuf::from(value)
            .canonicalize()
            .unwrap_or_else(|error| panic!("unable to resolve {name}: {error}"));
        assert!(
            !path.starts_with(manifest),
            "{name} must stay outside the source repository"
        );
        println!("cargo:rerun-if-changed={}", path.display());
        fs::read(path).unwrap_or_else(|error| panic!("unable to read {name}: {error}"))
    });
    fs::write(destination, contents).expect("write generated private input");
    println!("cargo:rerun-if-changed={}", destination.display());
}

fn copy_private_sleep_image(manifest: &std::path::Path, destination: &std::path::Path) {
    let contents = env::var_os("MOONLIGHT_SLEEP_BMP").map_or_else(Vec::new, |value| {
        let path = PathBuf::from(value)
            .canonicalize()
            .unwrap_or_else(|error| panic!("unable to resolve MOONLIGHT_SLEEP_BMP: {error}"));
        assert!(
            !path.starts_with(manifest),
            "MOONLIGHT_SLEEP_BMP must stay outside the source repository"
        );
        println!("cargo:rerun-if-changed={}", path.display());
        let bytes = fs::read(path)
            .unwrap_or_else(|error| panic!("unable to read MOONLIGHT_SLEEP_BMP: {error}"));
        assert!(
            valid_sleep_bmp(&bytes),
            "sleep image must be native 800x480 1-bpp BMP"
        );
        bytes
    });
    fs::write(destination, contents).expect("write generated private sleep image");
}

fn valid_sleep_bmp(bytes: &[u8]) -> bool {
    bytes.len() == 48_062
        && bytes.starts_with(b"BM")
        && u32::from_le_bytes(bytes[18..22].try_into().unwrap()) == 800
        && i32::from_le_bytes(bytes[22..26].try_into().unwrap()) == 480
        && u16::from_le_bytes(bytes[28..30].try_into().unwrap()) == 1
        && u32::from_le_bytes(bytes[30..34].try_into().unwrap()) == 0
}
