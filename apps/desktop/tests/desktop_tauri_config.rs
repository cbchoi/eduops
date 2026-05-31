use std::fs;
use std::path::PathBuf;

fn config_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json")
}

fn read_config() -> String {
    fs::read_to_string(config_path()).expect("apps/desktop/tauri.conf.json must exist")
}

fn slice_value_segment<'a>(content: &'a str, key_with_quotes: &str) -> &'a str {
    let after = content
        .split(key_with_quotes)
        .nth(1)
        .expect("expected key present in config");
    after.splitn(2, '\n').next().unwrap_or("")
}

#[test]
fn desktop_tauri_config_product_name_contains_eduops() {
    let content = read_config();
    assert!(
        content.contains("\"productName\""),
        "config must define productName"
    );
    let segment = slice_value_segment(&content, "\"productName\"");
    assert!(
        segment.contains("EduOps"),
        "productName value segment must contain EduOps; got: {segment}"
    );
}

#[test]
fn desktop_tauri_config_frontend_dist_references_desktop_ui_dist() {
    let content = read_config();
    assert!(
        content.contains("\"frontendDist\""),
        "config must define frontendDist"
    );
    let segment = slice_value_segment(&content, "\"frontendDist\"");
    assert!(
        segment.contains("../desktop-ui/dist"),
        "frontendDist value segment must reference ../desktop-ui/dist; got: {segment}"
    );
}

#[test]
fn desktop_tauri_config_has_no_updater_publish_or_external_url() {
    let content = read_config();
    assert!(
        !content.contains("\"updater\""),
        "config must not declare an updater requirement"
    );
    assert!(
        !content.contains("\"publish\""),
        "config must not declare a publish requirement"
    );
    assert!(
        !content.contains("http://"),
        "config must not embed http:// external URL"
    );
    assert!(
        !content.contains("https://"),
        "config must not embed https:// external URL"
    );
}

#[test]
fn desktop_tauri_config_window_title_equals_eduops_desktop() {
    let content = read_config();
    assert!(
        content.contains("\"title\""),
        "config must define a window title"
    );
    assert!(
        content.contains("\"EduOps Desktop\""),
        "configured window title must equal EduOps Desktop"
    );
}

#[test]
fn desktop_tauri_icon_png_exists_for_webview_launch_macro() {
    let icon_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("icons/icon.png");
    let bytes =
        fs::read(&icon_path).expect("Tauri launch macro requires apps/desktop/icons/icon.png");
    assert!(
        bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "icon must be a PNG file: {}",
        icon_path.display()
    );
    assert!(
        bytes.len() > 64,
        "icon PNG should not be an empty placeholder"
    );
}
