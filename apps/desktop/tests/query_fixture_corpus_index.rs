use eduops_api::{Actor, ActorRole, RequestEnvelope, ResultStatus};
use eduops_desktop::{FixtureCorpusIndex, query_fixture_corpus_index};
use serde_json::Value;

const COMMITTED_MANIFEST_JSON: &str = include_str!("../../../fixtures/slice-a/manifest.json");

#[test]
fn query_fixture_corpus_index_returns_committed_manifest_without_live_access() {
    let request = RequestEnvelope::new_command(
        "req-fixture-corpus-001",
        "corr-fixture-corpus-001",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.queryFixtureCorpusIndex",
        true,
        (),
    );

    assert!(!request.live_external_action);
    assert!(request.dry_run);

    let response = query_fixture_corpus_index(request);

    assert_eq!(response.status, ResultStatus::Ok);
    assert_eq!(response.request_id, "req-fixture-corpus-001");
    assert_eq!(response.correlation_id, "corr-fixture-corpus-001");
    assert_eq!(
        response.audit_event_ids,
        vec!["audit_query_fixture_corpus_index_req-fixture-corpus-001"]
    );

    let index: FixtureCorpusIndex = response.data.expect("fixture corpus index data");
    let committed_manifest: Value =
        serde_json::from_str(COMMITTED_MANIFEST_JSON).expect("committed manifest parses");

    assert_eq!(
        index.manifest_schema_version,
        committed_manifest["manifest_schema_version"]
            .as_str()
            .expect("manifest schema version")
    );
    assert_eq!(
        index.fixture_root,
        committed_manifest["fixture_root"]
            .as_str()
            .expect("manifest fixture root")
    );
    assert_eq!(
        index.generated_by,
        committed_manifest["generated_by"]
            .as_str()
            .expect("manifest generator")
    );
    assert_eq!(
        index.source_class,
        committed_manifest["source_class"]
            .as_str()
            .expect("manifest source class")
    );
    assert_eq!(index.manifest_schema_version, "0.1.0");
    assert_eq!(index.fixture_root, "fixtures/slice-a");
    assert_eq!(index.generated_by, "ralph-precomputed-manifest");
    assert_eq!(
        index.source_class,
        "controlled-precomputed-manifest-committed-to-repo"
    );
    assert!(!index.live_filesystem_scan_permitted);
    assert!(!index.live_actions_enabled);
    assert!(!index.filesystem_mutation_enabled);
    assert!(!index.git_execution_enabled);
    assert!(!index.credential_lookup_enabled);
    assert!(!index.network_request_enabled);

    assert_eq!(index.entries.len(), 1);
    let manifest_entries = committed_manifest["entries"]
        .as_array()
        .expect("manifest entries array");
    assert_eq!(index.entries.len(), manifest_entries.len());
    let entry = &index.entries[0];
    let manifest_entry = &manifest_entries[0];
    assert_eq!(
        entry.relative_path,
        manifest_entry["relative_path"]
            .as_str()
            .expect("manifest entry relative path")
    );
    assert_eq!(
        entry.byte_length,
        manifest_entry["byte_length"]
            .as_u64()
            .expect("manifest entry byte length")
    );
    assert_eq!(
        entry.sha256,
        manifest_entry["sha256"]
            .as_str()
            .expect("manifest entry sha256")
    );
    assert_eq!(entry.relative_path, "fixtures/slice-a/empty-course.json");
    assert_eq!(entry.byte_length, 288);
    assert_eq!(
        entry.sha256,
        "7b02f473f2a792060f6d27c8bafa58fc0c0b476d8564dfebbaa2ca242cdc2f12"
    );

    let mut sorted_entries = index.entries.clone();
    sorted_entries.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    assert_eq!(index.entries, sorted_entries);

    let debug_size = format!("{index:?}").len();
    assert!(
        debug_size <= 64 * 1024,
        "fixture corpus index response must stay under the 64 KiB IPC expansion limit"
    );
}

#[test]
fn query_fixture_corpus_index_is_deterministic_across_calls() {
    let request_a = RequestEnvelope::new_command(
        "req-fixture-corpus-002",
        "corr-fixture-corpus-002",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.queryFixtureCorpusIndex",
        true,
        (),
    );
    let request_b = RequestEnvelope::new_command(
        "req-fixture-corpus-002",
        "corr-fixture-corpus-002",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.queryFixtureCorpusIndex",
        true,
        (),
    );

    let response_a = query_fixture_corpus_index(request_a);
    let response_b = query_fixture_corpus_index(request_b);

    assert_eq!(response_a.status, response_b.status);
    assert_eq!(response_a.audit_event_ids, response_b.audit_event_ids);
    assert_eq!(response_a.data, response_b.data);
}
