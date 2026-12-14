//! Host-side page renderer: writes each screen to a PBM for visual review.
//!
//! Usage: cargo +esp run --example render_pages -- /tmp/pages

use std::fs;
use std::path::PathBuf;

use waveshare_epd397_rust_app::app::{render_current_screen, AppState, ScreenRoute};
use waveshare_epd397_rust_app::framebuffer::{FrameBuffer, HEIGHT, ROW_BYTES, WIDTH};

fn main() -> anyhow::Result<()> {
    let out = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "/tmp/pages".into()));
    fs::create_dir_all(&out)?;

    let routes = [
        ("home", ScreenRoute::Home),
        ("device_info", ScreenRoute::DeviceInfo),
        ("weather", ScreenRoute::Weather),
        ("calendar", ScreenRoute::Calendar),
        ("dictionary", ScreenRoute::Dictionary),
        ("network", ScreenRoute::Network),
        ("settings", ScreenRoute::Settings),
        ("audio", ScreenRoute::Audio),
        ("files", ScreenRoute::Files),
    ];

    for (name, route) in routes {
        let mut state = AppState::default();
        state.router.navigate_to(route);
        let mut frame = FrameBuffer::new_white();
        render_current_screen(&mut frame, &state)?;
        let path = out.join(format!("{name}.pbm"));
        fs::write(&path, pbm(&frame))?;
        println!("{} -> {}", name, path.display());
    }
    Ok(())
}

fn pbm(frame: &FrameBuffer) -> Vec<u8> {
    let mut out = format!("P4\n{} {}\n", WIDTH, HEIGHT).into_bytes();
    for row in frame.as_bytes().chunks(ROW_BYTES) {
        out.extend(row.iter().map(|byte| !byte));
    }
    out
}
