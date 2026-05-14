use eduops_config::{
    ConfigRecord, ConfigScope, OfflineFixtureRun, assert_offline_fixture_isolated,
    merge_effective_config, validate_config_records,
};

#[test]
fn unknown_protected_key_fails_safe_with_read_only_evidence() {
    let records = vec![ConfigRecord::new(
        ConfigScope::RuntimeOverride,
        "github.token.raw",
        "\"ghp_should_not_be_accepted\"",
        "cli --dry-run",
        "application-core",
    )];

    let evidence = validate_config_records(&records).expect_err("protected key is rejected");
    assert_eq!(evidence.code, "EDUOPS_CONFIG_UNKNOWN_PROTECTED_KEY");
    assert!(evidence.safe_read_only_boot);
    assert_eq!(evidence.network_adapter_calls, 0);

    let merge_error = merge_effective_config(records).expect_err("unsafe record is not merged");
    assert_eq!(merge_error.code, "EDUOPS_CONFIG_UNKNOWN_PROTECTED_KEY");
}

#[test]
fn offline_fixture_records_zero_network_or_github_calls() {
    let records = vec![
        ConfigRecord::new(
            ConfigScope::AppDefault,
            "offline.enabled",
            "true",
            "packaged-defaults",
            "system",
        ),
        ConfigRecord::new(
            ConfigScope::RuntimeOverride,
            "diagnostics.fixture_mode",
            "true",
            "cli --offline --dry-run",
            "application-core",
        ),
    ];

    let effective = merge_effective_config(records).expect("offline config merges");
    let evidence = assert_offline_fixture_isolated(OfflineFixtureRun {
        effective_config_hash: effective.effective_hash_sha256.clone(),
        offline_mode: true,
        network_adapter_calls: 0,
        github_adapter_calls: 0,
        live_external_action: false,
    })
    .expect("offline fixture is isolated");

    assert_eq!(
        evidence.effective_config_hash,
        effective.effective_hash_sha256
    );
    assert_eq!(evidence.network_adapter_calls, 0);
    assert_eq!(evidence.github_adapter_calls, 0);
    assert!(!evidence.live_external_action);
    assert!(
        evidence
            .audit_event_id
            .contains("offline_fixture_zero_calls")
    );
}
