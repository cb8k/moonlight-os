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
    let contents = env::var_os("MOONLIGHT_SLEEP_BMP").map_or_else(blank_sleep_bmp, |value| {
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

/// Blank white native-panel BMP used when no private sleep image is provided,
/// so a fresh clone builds and tests pass without MOONLIGHT_SLEEP_BMP.
fn blank_sleep_bmp() -> Vec<u8> {
    let mut bytes = vec![0xFF_u8; 48_062];
    bytes[0] = b'B';
    bytes[1] = b'M';
    bytes[2..6].copy_from_slice(&48_062_u32.to_le_bytes());
    bytes[6..10].copy_from_slice(&[0; 4]);
    bytes[10..14].copy_from_slice(&62_u32.to_le_bytes());
    bytes[14..18].copy_from_slice(&40_u32.to_le_bytes());
    bytes[18..22].copy_from_slice(&800_i32.to_le_bytes());
    bytes[22..26].copy_from_slice(&480_i32.to_le_bytes());
    bytes[26..28].copy_from_slice(&1_u16.to_le_bytes());
    bytes[28..30].copy_from_slice(&1_u16.to_le_bytes());
    bytes[30..34].copy_from_slice(&[0; 4]);
    bytes[34..38].copy_from_slice(&48_000_u32.to_le_bytes());
    bytes[38..54].copy_from_slice(&[0; 16]);
    bytes[54..58].copy_from_slice(&[0, 0, 0, 0]);
    bytes[58..62].copy_from_slice(&[255, 255, 255, 0]);
    bytes
}
