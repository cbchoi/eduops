#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use eduops_domain::{StudentLocalCheckoutReadRequest, read_student_local_checkout};

fn fresh_workspace(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "eduops-m7-student-local-checkout-read-outside-{label}-{}",
        std::process::id()
    ));
    if root.exists() {
        fs::remove_dir_all(&root).expect("remove stale workspace");
    }
    fs::create_dir_all(&root).expect("create fresh workspace");
    root
}

fn fresh_outside_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "eduops-m7-student-local-checkout-outside-target-{label}-{}",
        std::process::id()
    ));
    if root.exists() {
        fs::remove_dir_all(&root).expect("remove stale outside");
    }
    fs::create_dir_all(&root).expect("create outside root");
    root
}

fn baseline_request(
    workspace_root: &Path,
    read_id: &str,
    relative_repo_path: &str,
    expected_files: Vec<&str>,
) -> StudentLocalCheckoutReadRequest {
    StudentLocalCheckoutReadRequest {
        read_id: read_id.to_string(),
        approved_dry_run_plan_id: format!("audit_clone_readonly_plan_{read_id}"),
        approval_predecessor_mode: "student_local_checkout".to_string(),
        workspace_path_label: format!("student-local-checkout-{read_id}"),
        workspace_root_path: workspace_root.to_string_lossy().to_string(),
        relative_repo_path: relative_repo_path.to_string(),
        expected_files: expected_files.into_iter().map(String::from).collect(),
        safe_read_byte_cap: 262_144,
        requested_by_role: "student".to_string(),
        requested_at_utc: "2026-05-16T00:00:00Z".to_string(),
    }
}

#[test]
fn symlink_target_outside_workspace_aborts_with_read_outside_workspace() {
    let ws = fresh_workspace("escape-symlink");
    let repo_rel = "local-checkouts/repo_escape";
    let repo_root = ws.join(repo_rel);
    fs::create_dir_all(repo_root.join("src")).expect("mkdir repo src");

    let outside = fresh_outside_root("escape-symlink");
    let outside_file = outside.join("not-a-real-secret.txt");
    fs::write(&outside_file, b"outside fixture content\n").expect("write outside fixture");

    let link_path = repo_root.join("src/escape.txt");
    symlink(&outside_file, &link_path).expect("create escaping symlink");

    let r = baseline_request(&ws, "escape", repo_rel, vec!["src/escape.txt"]);
    let err = read_student_local_checkout(&r).expect_err("escaping symlink must reject");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_READ_OUTSIDE_WORKSPACE");

    // Defense-in-depth: rejection text must not echo any offending fixture bytes.
    let outside_path_str = outside_file.to_string_lossy();
    assert!(
        !err.code.contains(&*outside_path_str),
        "rejection code must not leak outside path"
    );
    assert!(
        !err.message.contains(&*outside_path_str),
        "rejection message must not leak outside path"
    );
    assert!(
        !err.message.contains("outside fixture content"),
        "rejection message must not leak outside file content"
    );
}

#[test]
fn symlink_pointing_into_sibling_outside_repo_root_aborts_with_read_outside_workspace() {
    // Symlink targets a sibling outside the repo_root but still inside the workspace root.
    // The spec §4 rule 5 boundary is the canonical repo_root (workspace_root_path joined with
    // relative_repo_path), so reads that resolve outside the repo_root must reject.
    let ws = fresh_workspace("escape-sibling");
    let repo_rel = "local-checkouts/repo_sibling";
    let repo_root = ws.join(repo_rel);
    fs::create_dir_all(repo_root.join("src")).expect("mkdir repo src");

    let sibling_dir = ws.join("other-repo");
    fs::create_dir_all(&sibling_dir).expect("mkdir sibling");
    let sibling_file = sibling_dir.join("leak.txt");
    fs::write(&sibling_file, b"sibling fixture\n").expect("write sibling fixture");

    let link_path = repo_root.join("src/leak.txt");
    symlink(&sibling_file, &link_path).expect("create escaping symlink");

    let r = baseline_request(&ws, "sibling", repo_rel, vec!["src/leak.txt"]);
    let err = read_student_local_checkout(&r).expect_err("sibling-target symlink must reject");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_READ_OUTSIDE_WORKSPACE");
}

#[test]
fn symlink_target_inside_repo_root_is_accepted() {
    let ws = fresh_workspace("link-inside");
    let repo_rel = "local-checkouts/repo_inside";
    let repo_root = ws.join(repo_rel);
    fs::create_dir_all(repo_root.join("src")).expect("mkdir repo src");

    let real_path = repo_root.join("src/real.c");
    fs::write(&real_path, b"int main(){return 0;}\n").expect("write real file");

    let link_path = repo_root.join("src/link.c");
    symlink(&real_path, &link_path).expect("create internal symlink");

    let r = baseline_request(&ws, "inside", repo_rel, vec!["src/link.c"]);
    let ev = read_student_local_checkout(&r).expect("inside-boundary symlink must succeed");
    assert_eq!(ev.accepted_file_count, 1);
    assert_eq!(ev.rejected_file_count, 0);
}

#[test]
fn legitimate_plain_file_read_remains_accepted() {
    let ws = fresh_workspace("plain");
    let repo_rel = "local-checkouts/repo_plain";
    let repo_root = ws.join(repo_rel);
    fs::create_dir_all(repo_root.join("src")).expect("mkdir repo src");
    fs::write(repo_root.join("src/main.c"), b"int main(){return 0;}\n").expect("write");

    let r = baseline_request(&ws, "plain", repo_rel, vec!["src/main.c"]);
    let ev = read_student_local_checkout(&r).expect("plain happy-path must succeed");
    assert_eq!(ev.accepted_file_count, 1);
    assert_eq!(ev.rejected_file_count, 0);
}
