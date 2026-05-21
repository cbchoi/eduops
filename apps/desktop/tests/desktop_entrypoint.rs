use std::fs;
use std::path::PathBuf;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_text(path: PathBuf) -> String {
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("expected file to exist at {}: {}", path.display(), err))
}

#[test]
fn desktop_binary_entrypoint_main_rs_exists() {
    let main_rs = manifest_dir().join("src").join("main.rs");
    assert!(
        main_rs.exists(),
        "apps/desktop/src/main.rs must exist for the path-B Tauri 2 binary entrypoint"
    );
}

#[test]
fn desktop_binary_entrypoint_main_rs_wires_tauri_builder() {
    let content = read_text(manifest_dir().join("src").join("main.rs"));
    assert!(
        content.contains("fn main"),
        "main.rs must declare a fn main entrypoint"
    );
    assert!(
        content.contains("tauri::Builder"),
        "main.rs must use tauri::Builder to construct the Tauri 2 application"
    );
    assert!(
        content.contains("tauri::generate_context!"),
        "main.rs must call tauri::generate_context!() so the Tauri 2 host loads tauri.conf.json"
    );
}

#[test]
fn desktop_binary_entrypoint_main_rs_preserves_session_capability_only() {
    let content = read_text(manifest_dir().join("src").join("main.rs"));
    assert!(
        content.contains("query_session_capabilities"),
        "main.rs must reference query_session_capabilities; it is one of the authorized IPC commands per Desktop IPC Expansion Specification §3"
    );
    let forbidden = [
        "updater",
        "fs_scope",
        "shell_scope",
        "tauri_plugin_updater",
        "tauri_plugin_shell",
        "tauri_plugin_fs",
        "tauri_plugin_http",
        "tauri_plugin_dialog",
        "tauri_plugin_store",
        "http_request",
        "reqwest",
    ];
    for needle in forbidden {
        assert!(
            !content.contains(needle),
            "main.rs must not reference {needle}; the path-B increments forbid updater/publish/shell-write/filesystem-write/credential/remote/network/installer behavior"
        );
    }
}

#[test]
fn desktop_binary_entrypoint_main_rs_wires_query_app_metadata_command() {
    let content = read_text(manifest_dir().join("src").join("main.rs"));
    assert!(
        content.contains("query_app_metadata"),
        "main.rs must reference the library handler query_app_metadata per Desktop IPC Expansion Specification §3"
    );
    assert!(
        content.contains("query_app_metadata_command"),
        "main.rs must declare the Tauri wrapper query_app_metadata_command analogous to query_session_capabilities_command"
    );
    assert!(
        content.contains("query_session_capabilities_command"),
        "main.rs must retain the existing query_session_capabilities_command Tauri wrapper"
    );
    assert!(
        content.contains("generate_handler!"),
        "main.rs must use tauri::generate_handler! to register IPC commands"
    );
    let handler_start = content
        .find("generate_handler!")
        .expect("generate_handler! invocation must be present");
    let handler_tail = &content[handler_start..];
    let handler_close = handler_tail
        .find(']')
        .expect("generate_handler! invocation must close with ]");
    let handler_block = &handler_tail[..handler_close];
    assert!(
        handler_block.contains("query_session_capabilities_command"),
        "generate_handler! must register query_session_capabilities_command"
    );
    assert!(
        handler_block.contains("query_app_metadata_command"),
        "generate_handler! must register query_app_metadata_command alongside query_session_capabilities_command"
    );
}

#[test]
fn desktop_binary_entrypoint_main_rs_wires_query_runtime_environment_command() {
    let content = read_text(manifest_dir().join("src").join("main.rs"));
    assert!(
        content.contains("query_runtime_environment"),
        "main.rs must reference the library handler query_runtime_environment per Desktop IPC Expansion Specification §3"
    );
    assert!(
        content.contains("query_runtime_environment_command"),
        "main.rs must declare the Tauri wrapper query_runtime_environment_command analogous to query_app_metadata_command"
    );
    assert!(
        content.contains("query_session_capabilities_command"),
        "main.rs must retain the existing query_session_capabilities_command Tauri wrapper"
    );
    assert!(
        content.contains("query_app_metadata_command"),
        "main.rs must retain the existing query_app_metadata_command Tauri wrapper"
    );
    assert!(
        content.contains("generate_handler!"),
        "main.rs must use tauri::generate_handler! to register IPC commands"
    );
    let handler_start = content
        .find("generate_handler!")
        .expect("generate_handler! invocation must be present");
    let handler_tail = &content[handler_start..];
    let handler_close = handler_tail
        .find(']')
        .expect("generate_handler! invocation must close with ]");
    let handler_block = &handler_tail[..handler_close];
    assert!(
        handler_block.contains("query_session_capabilities_command"),
        "generate_handler! must register query_session_capabilities_command"
    );
    assert!(
        handler_block.contains("query_app_metadata_command"),
        "generate_handler! must register query_app_metadata_command"
    );
    assert!(
        handler_block.contains("query_runtime_environment_command"),
        "generate_handler! must register query_runtime_environment_command alongside the other two commands"
    );
}

#[test]
fn desktop_binary_entrypoint_main_rs_wires_query_d6_evidence_template_shape_command() {
    let content = read_text(manifest_dir().join("src").join("main.rs"));
    assert!(
        content.contains("query_d6_evidence_template_shape"),
        "main.rs must reference the library handler query_d6_evidence_template_shape per Desktop IPC Expansion Specification §3"
    );
    assert!(
        content.contains("query_d6_evidence_template_shape_command"),
        "main.rs must declare the Tauri wrapper query_d6_evidence_template_shape_command analogous to query_runtime_environment_command"
    );
    assert!(
        content.contains("query_session_capabilities_command"),
        "main.rs must retain the existing query_session_capabilities_command Tauri wrapper"
    );
    assert!(
        content.contains("query_app_metadata_command"),
        "main.rs must retain the existing query_app_metadata_command Tauri wrapper"
    );
    assert!(
        content.contains("query_runtime_environment_command"),
        "main.rs must retain the existing query_runtime_environment_command Tauri wrapper"
    );
    assert!(
        content.contains("generate_handler!"),
        "main.rs must use tauri::generate_handler! to register IPC commands"
    );
    let handler_start = content
        .find("generate_handler!")
        .expect("generate_handler! invocation must be present");
    let handler_tail = &content[handler_start..];
    let handler_close = handler_tail
        .find(']')
        .expect("generate_handler! invocation must close with ]");
    let handler_block = &handler_tail[..handler_close];
    assert!(
        handler_block.contains("query_session_capabilities_command"),
        "generate_handler! must register query_session_capabilities_command"
    );
    assert!(
        handler_block.contains("query_app_metadata_command"),
        "generate_handler! must register query_app_metadata_command"
    );
    assert!(
        handler_block.contains("query_runtime_environment_command"),
        "generate_handler! must register query_runtime_environment_command"
    );
    assert!(
        handler_block.contains("query_d6_evidence_template_shape_command"),
        "generate_handler! must register query_d6_evidence_template_shape_command alongside the other three commands"
    );
}

#[test]
fn desktop_binary_entrypoint_main_rs_wires_query_fixture_corpus_index_command() {
    let content = read_text(manifest_dir().join("src").join("main.rs"));
    assert!(
        content.contains("query_fixture_corpus_index"),
        "main.rs must reference the library handler query_fixture_corpus_index per Desktop IPC Expansion Specification §3"
    );
    assert!(
        content.contains("query_fixture_corpus_index_command"),
        "main.rs must declare the Tauri wrapper query_fixture_corpus_index_command analogous to query_d6_evidence_template_shape_command"
    );
    assert!(
        content.contains("query_session_capabilities_command"),
        "main.rs must retain the existing query_session_capabilities_command Tauri wrapper"
    );
    assert!(
        content.contains("query_app_metadata_command"),
        "main.rs must retain the existing query_app_metadata_command Tauri wrapper"
    );
    assert!(
        content.contains("query_runtime_environment_command"),
        "main.rs must retain the existing query_runtime_environment_command Tauri wrapper"
    );
    assert!(
        content.contains("query_d6_evidence_template_shape_command"),
        "main.rs must retain the existing query_d6_evidence_template_shape_command Tauri wrapper"
    );
    assert!(
        content.contains("generate_handler!"),
        "main.rs must use tauri::generate_handler! to register IPC commands"
    );
    let handler_start = content
        .find("generate_handler!")
        .expect("generate_handler! invocation must be present");
    let handler_tail = &content[handler_start..];
    let handler_close = handler_tail
        .find(']')
        .expect("generate_handler! invocation must close with ]");
    let handler_block = &handler_tail[..handler_close];
    assert!(
        handler_block.contains("query_session_capabilities_command"),
        "generate_handler! must register query_session_capabilities_command"
    );
    assert!(
        handler_block.contains("query_app_metadata_command"),
        "generate_handler! must register query_app_metadata_command"
    );
    assert!(
        handler_block.contains("query_runtime_environment_command"),
        "generate_handler! must register query_runtime_environment_command"
    );
    assert!(
        handler_block.contains("query_d6_evidence_template_shape_command"),
        "generate_handler! must register query_d6_evidence_template_shape_command"
    );
    assert!(
        handler_block.contains("query_fixture_corpus_index_command"),
        "generate_handler! must register query_fixture_corpus_index_command alongside the other four commands"
    );
}

#[test]
fn desktop_binary_entrypoint_main_rs_wires_query_slice_a_evidence_summary_command() {
    let content = read_text(manifest_dir().join("src").join("main.rs"));
    assert!(
        content.contains("query_slice_a_evidence_summary"),
        "main.rs must reference the library handler query_slice_a_evidence_summary per Desktop IPC Expansion Specification §3"
    );
    assert!(
        content.contains("query_slice_a_evidence_summary_command"),
        "main.rs must declare the Tauri wrapper query_slice_a_evidence_summary_command analogous to query_fixture_corpus_index_command"
    );
    assert!(
        content.contains("query_session_capabilities_command"),
        "main.rs must retain the existing query_session_capabilities_command Tauri wrapper"
    );
    assert!(
        content.contains("query_app_metadata_command"),
        "main.rs must retain the existing query_app_metadata_command Tauri wrapper"
    );
    assert!(
        content.contains("query_runtime_environment_command"),
        "main.rs must retain the existing query_runtime_environment_command Tauri wrapper"
    );
    assert!(
        content.contains("query_d6_evidence_template_shape_command"),
        "main.rs must retain the existing query_d6_evidence_template_shape_command Tauri wrapper"
    );
    assert!(
        content.contains("query_fixture_corpus_index_command"),
        "main.rs must retain the existing query_fixture_corpus_index_command Tauri wrapper"
    );
    assert!(
        content.contains("generate_handler!"),
        "main.rs must use tauri::generate_handler! to register IPC commands"
    );
    let handler_start = content
        .find("generate_handler!")
        .expect("generate_handler! invocation must be present");
    let handler_tail = &content[handler_start..];
    let handler_close = handler_tail
        .find(']')
        .expect("generate_handler! invocation must close with ]");
    let handler_block = &handler_tail[..handler_close];
    assert!(
        handler_block.contains("query_session_capabilities_command"),
        "generate_handler! must register query_session_capabilities_command"
    );
    assert!(
        handler_block.contains("query_app_metadata_command"),
        "generate_handler! must register query_app_metadata_command"
    );
    assert!(
        handler_block.contains("query_runtime_environment_command"),
        "generate_handler! must register query_runtime_environment_command"
    );
    assert!(
        handler_block.contains("query_d6_evidence_template_shape_command"),
        "generate_handler! must register query_d6_evidence_template_shape_command"
    );
    assert!(
        handler_block.contains("query_fixture_corpus_index_command"),
        "generate_handler! must register query_fixture_corpus_index_command"
    );
    assert!(
        handler_block.contains("query_slice_a_evidence_summary_command"),
        "generate_handler! must register query_slice_a_evidence_summary_command alongside the other five commands"
    );
}

#[test]
fn desktop_cargo_toml_declares_minimal_tauri_dependency_set() {
    let cargo = read_text(manifest_dir().join("Cargo.toml"));
    assert!(
        cargo.contains("[[bin]]"),
        "Cargo.toml must declare a [[bin]] target for the desktop entrypoint"
    );
    assert!(
        cargo.contains("path = \"src/main.rs\""),
        "Cargo.toml [[bin]] target must point to src/main.rs"
    );
    assert!(
        cargo.contains("tauri ="),
        "Cargo.toml must depend on tauri for the Tauri 2 host"
    );
    assert!(
        cargo.contains("[build-dependencies]") && cargo.contains("tauri-build"),
        "Cargo.toml must declare tauri-build under [build-dependencies] for the Tauri 2 build script"
    );
    assert!(
        cargo.contains("serde =") && cargo.contains("serde_json"),
        "Cargo.toml must declare serde and serde_json for IPC payload serialization"
    );
    let forbidden_crates = [
        "tauri-plugin-updater",
        "tauri-plugin-shell",
        "tauri-plugin-fs",
        "tauri-plugin-http",
        "tauri-plugin-dialog",
        "tauri-plugin-store",
    ];
    for needle in forbidden_crates {
        assert!(
            !cargo.contains(needle),
            "Cargo.toml must not depend on {needle}; the first path-B increment forbids updater/publish/shell-write/filesystem-write/credential/remote/network/installer plugin authority"
        );
    }
}

#[test]
fn desktop_build_rs_invokes_tauri_build() {
    let build_rs = manifest_dir().join("build.rs");
    let content = read_text(build_rs);
    assert!(
        content.contains("tauri_build"),
        "build.rs must invoke tauri_build so the Tauri 2 build script generates host glue"
    );
}
