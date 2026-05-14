use eduops_credentials::{
    CredentialProvider, CredentialReferenceStore, CredentialStatus,
    RegisterCredentialReferenceRequest, RotateCredentialReferenceRequest,
};

#[test]
fn credential_reference_lifecycle_never_persists_raw_secret_material() {
    let mut store = CredentialReferenceStore::default();
    let raw_fixture_token = "github_pat_fixture_secret_should_not_persist";

    let registered = store
        .register_reference(RegisterCredentialReferenceRequest {
            provider: CredentialProvider::GitHub,
            proof: raw_fixture_token.to_string(),
            allowed_scopes: vec!["github.clone".to_string()],
            dry_run: true,
            created_by: "instructor".to_string(),
        })
        .expect("fixture-safe registration succeeds");

    assert_eq!(registered.status, CredentialStatus::Active);
    assert_eq!(registered.provider, CredentialProvider::GitHub);
    assert!(registered.credential_ref_id.starts_with("cred_github_"));
    assert_eq!(registered.fingerprint_sha256.len(), 64);
    assert!(!registered.audit_event.contains(raw_fixture_token));
    assert!(!registered.redacted_record().contains(raw_fixture_token));
    assert!(
        registered
            .redacted_record()
            .contains(&registered.credential_ref_id)
    );

    let status = store
        .get_status(&registered.credential_ref_id)
        .expect("registered ref has status");
    assert_eq!(status.status, CredentialStatus::Active);
    assert!(!status.redacted_record().contains(raw_fixture_token));

    let rotated = store
        .rotate_reference(RotateCredentialReferenceRequest {
            credential_ref_id: registered.credential_ref_id.clone(),
            proof: "github_pat_replacement_secret_should_not_persist".to_string(),
            reason: "scheduled-fixture-rotation".to_string(),
            rotated_by: "instructor".to_string(),
        })
        .expect("rotation succeeds");
    assert_ne!(
        rotated.new_ref.credential_ref_id,
        registered.credential_ref_id
    );
    assert_eq!(rotated.old_ref.status, CredentialStatus::Revoked);
    assert_eq!(rotated.new_ref.status, CredentialStatus::Active);
    assert!(!rotated.redacted_record().contains("github_pat_replacement"));

    let revoked = store
        .revoke_reference(&rotated.new_ref.credential_ref_id, "course closed")
        .expect("revocation succeeds");
    assert_eq!(revoked.status, CredentialStatus::Revoked);
    assert!(!revoked.redacted_record().contains("github_pat_"));
}
