use std::fs;

use eduops_domain::Course;
use eduops_storage::{
    LoadCourseRequest, LocalStorageAdapter, OpenWorkspaceRequest, SaveCourseRequest, StorageAdapter,
};

#[test]
fn m1_t3_local_storage_saves_and_loads_empty_course_without_live_action() {
    let workspace_root = std::env::temp_dir().join(format!("eduops-m1-t3-{}", std::process::id()));
    if workspace_root.exists() {
        fs::remove_dir_all(&workspace_root).expect("remove stale test workspace");
    }

    let adapter = LocalStorageAdapter::default();
    let workspace = adapter
        .open_workspace(OpenWorkspaceRequest {
            workspace_root: workspace_root.clone(),
            schema_version: "eduops.local-workspace/0.1".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("open local workspace");

    assert!(workspace.created);
    assert!(workspace.manifest_path.exists());
    assert_eq!(workspace.schema_version, "eduops.local-workspace/0.1");

    let course = Course::new_empty(
        "course_sweng101_2026-spring",
        "SWENG101",
        "Software Engineering",
        "2026-Spring",
        "ko-KR",
        "Asia/Seoul",
        workspace_root
            .join("course_sweng101_2026-spring")
            .display()
            .to_string(),
    );

    let saved = adapter
        .save_course(SaveCourseRequest {
            course_id: course.course_id.clone(),
            course: course.clone(),
            expected_schema_version: "eduops.course/0.1".to_string(),
        })
        .expect("save course");

    assert!(saved.path.exists());
    assert!(saved.bytes_written > 0);
    assert_eq!(saved.sha256.len(), 64);
    assert!(
        saved
            .audit_event_id
            .starts_with("audit_storage_save_course_")
    );

    let loaded = adapter
        .load_course(LoadCourseRequest {
            course_id: course.course_id.clone(),
            expected_schema_version: "eduops.course/0.1".to_string(),
        })
        .expect("load course");

    assert_eq!(loaded.course_id, course.course_id);
    assert_eq!(loaded.schema_version, "eduops.course/0.1");
    assert_eq!(loaded.sha256, saved.sha256);
    assert!(loaded.loaded_at_utc.ends_with('Z'));

    fs::remove_dir_all(&workspace_root).expect("cleanup test workspace");
}
