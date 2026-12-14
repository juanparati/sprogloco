use std::fs;
use std::path::PathBuf;

use laravel::testing::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
    display: String,
    icons: Vec<Icon>,
}

#[derive(Deserialize)]
struct Icon {
    src: String,
    sizes: String,
}

#[laravel::test]
async fn pages_link_the_manifest_and_the_apple_web_app_tags(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see_html(r#"<link rel="manifest" href="/webmanifest.json">"#)
        .assert_see_html(r#"<meta name="apple-mobile-web-app-capable" content="yes">"#)
        .assert_see_html(r#"<link rel="apple-touch-icon" href="/apple-touch-icon.png">"#);
}

#[laravel::test]
async fn the_manifest_icons_exist_with_the_declared_sizes(_app: Application) -> laravel::Result<()> {
    let manifest: Manifest = serde_json::from_str(&fs::read_to_string(public_path("webmanifest.json"))?)?;

    assert_eq!(manifest.display, "standalone");
    assert!(!manifest.icons.is_empty());

    for icon in &manifest.icons {
        let path = public_path(icon.src.trim_start_matches('/'));

        assert!(path.exists(), "{} is missing.", icon.src);

        let (width, height) = png_size(&path)?;

        assert_eq!(
            icon.sizes,
            format!("{width}x{height}"),
            "{} has the wrong size.",
            icon.src
        );
    }

    Ok(())
}

fn public_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("public").join(path)
}

/// Read the width and height a PNG declares in its header chunk.
fn png_size(path: &PathBuf) -> laravel::Result<(u32, u32)> {
    let bytes = fs::read(path)?;
    let dimension = |start: usize| u32::from_be_bytes(bytes[start..start + 4].try_into().unwrap());

    Ok((dimension(16), dimension(20)))
}
