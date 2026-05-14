use eduops_config::{ConfigRecord, ConfigScope, merge_effective_config};

#[test]
fn deterministic_merge_applies_scope_precedence_and_effective_hash() {
    let records = vec![
        ConfigRecord::new(
            ConfigScope::AppDefault,
            "ui.locale",
            "\"en-US\"",
            "packaged-defaults",
            "system",
        ),
        ConfigRecord::new(
            ConfigScope::Repository,
            "repository.evidence_mode",
            "\"local-fixture\"",
            "repo/.eduops/repository.config.json",
            "instructor",
        ),
        ConfigRecord::new(
            ConfigScope::User,
            "ui.locale",
            "\"ko-KR\"",
            "profile/config.json",
            "instructor",
        ),
        ConfigRecord::new(
            ConfigScope::Course,
            "course.policy.allow_late_submission",
            "false",
            "course/.eduops/course.config.json",
            "instructor",
        ),
        ConfigRecord::new(
            ConfigScope::RuntimeOverride,
            "diagnostics.fixture_mode",
            "true",
            "cli --dry-run",
            "application-core",
        ),
    ];

    let first = merge_effective_config(records.clone()).expect("merge succeeds");
    let second =
        merge_effective_config(records.into_iter().rev().collect()).expect("merge succeeds");

    assert_eq!(first.canonical_json, second.canonical_json);
    assert_eq!(first.effective_hash_sha256, second.effective_hash_sha256);
    assert_eq!(first.effective_hash_sha256.len(), 64);
    assert_eq!(first.value("ui.locale"), Some("\"ko-KR\""));
    assert_eq!(
        first.value("repository.evidence_mode"),
        Some("\"local-fixture\"")
    );
    assert_eq!(first.value("diagnostics.fixture_mode"), Some("true"));
    assert_eq!(first.merge_trace.len(), 5);
    assert!(
        first
            .merge_trace
            .iter()
            .any(|entry| entry.key == "ui.locale" && entry.scope == ConfigScope::User)
    );
    assert!(
        first
            .canonical_json
            .contains("\"schema_version\":\"eduops.config/0.1\"")
    );
    assert!(first.canonical_json.contains("\"effective\""));
}
