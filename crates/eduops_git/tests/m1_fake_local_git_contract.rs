use std::fs;

use eduops_git::{
    CheckpointRequest, FakeLocalGitAdapter, GitAdapter, GitStatusRequest, InitLocalWorkspaceRequest,
};

#[test]
fn m1_t4_fake_local_git_records_checkpoint_without_remote_or_external_call() {
    let workspace_path = std::env::temp_dir().join(format!("eduops-m1-t4-{}", std::process::id()));
    if workspace_path.exists() {
        fs::remove_dir_all(&workspace_path).expect("remove stale fake git workspace");
    }
    fs::create_dir_all(&workspace_path).expect("create fake git workspace");
    fs::write(workspace_path.join("course.json"), b"{}\n").expect("write fixture file");

    let adapter = FakeLocalGitAdapter::default();
    let workspace = adapter
        .init_local_workspace(InitLocalWorkspaceRequest {
            workspace_path: workspace_path.clone(),
            fixture_template_path: None,
            adapter_mode: "fake-local".to_string(),
            live_external_action: false,
        })
        .expect("init fake-local workspace");

    assert_eq!(workspace.remote_count, 0);
    assert!(!workspace.external_side_effect_made);
    assert!(workspace.audit_event_id.starts_with("audit_git_init_"));
    assert!(!adapter.external_call_made());

    let status = adapter
        .status(GitStatusRequest {
            workspace_path: workspace_path.clone(),
        })
        .expect("status");
    assert!(status.remote_urls.is_empty());
    assert!(status.untracked_paths.contains(&"course.json".to_string()));
    assert_eq!(status.status_digest.len(), 64);

    adapter
        .assert_no_remote(GitStatusRequest {
            workspace_path: workspace_path.clone(),
        })
        .expect("no remote");

    let checkpoint = adapter
        .checkpoint(CheckpointRequest {
            workspace_path: workspace_path.clone(),
            message: "M1-T4 fake checkpoint".to_string(),
            included_paths: vec!["course.json".to_string()],
            require_no_remote: true,
        })
        .expect("checkpoint");

    assert!(checkpoint.checkpoint_id.starts_with("checkpoint_"));
    assert_eq!(checkpoint.included_paths, vec!["course.json"]);
    assert_eq!(checkpoint.manifest_sha256.len(), 64);
    assert!(
        checkpoint
            .audit_event_id
            .starts_with("audit_git_checkpoint_")
    );

    fs::remove_dir_all(&workspace_path).expect("cleanup fake git workspace");
}
