#![forbid(unsafe_code)]

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

pub mod github;

pub trait GitAdapter {
    fn adapter_id(&self) -> &'static str;
    fn external_call_made(&self) -> bool {
        false
    }
    fn init_local_workspace(
        &self,
        request: InitLocalWorkspaceRequest,
    ) -> Result<GitWorkspaceEvidence, GitAdapterError>;
    fn status(&self, request: GitStatusRequest) -> Result<GitStatusEvidence, GitAdapterError>;
    fn checkpoint(&self, request: CheckpointRequest)
    -> Result<CheckpointEvidence, GitAdapterError>;
    fn assert_no_remote(
        &self,
        request: GitStatusRequest,
    ) -> Result<NoRemoteEvidence, GitAdapterError>;
}

#[derive(Debug, Default)]
pub struct FakeLocalGitAdapter;

impl GitAdapter for FakeLocalGitAdapter {
    fn adapter_id(&self) -> &'static str {
        "fake-local-git"
    }

    fn init_local_workspace(
        &self,
        request: InitLocalWorkspaceRequest,
    ) -> Result<GitWorkspaceEvidence, GitAdapterError> {
        if request.adapter_mode != "fake-local" || request.live_external_action {
            return Err(GitAdapterError::new("EDUOPS_GATE_FAKE_LOCAL_GIT_ONLY"));
        }
        fs::create_dir_all(request.workspace_path.join(".eduops-fake-git"))?;
        fs::write(
            request.workspace_path.join(".eduops-fake-git/HEAD"),
            b"refs/heads/main\n",
        )?;
        Ok(GitWorkspaceEvidence {
            workspace_path: request.workspace_path,
            head_ref: "refs/heads/main".to_string(),
            remote_count: 0,
            external_side_effect_made: false,
            audit_event_id: "audit_git_init_fake_local".to_string(),
        })
    }

    fn status(&self, request: GitStatusRequest) -> Result<GitStatusEvidence, GitAdapterError> {
        let mut untracked_paths = Vec::new();
        for entry in fs::read_dir(&request.workspace_path)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name != ".eduops-fake-git" {
                untracked_paths.push(name);
            }
        }
        untracked_paths.sort();
        Ok(GitStatusEvidence {
            changed_paths: Vec::new(),
            untracked_paths: untracked_paths.clone(),
            remote_urls: Vec::new(),
            status_digest: fake_digest(&untracked_paths.join("\n")),
        })
    }

    fn checkpoint(
        &self,
        request: CheckpointRequest,
    ) -> Result<CheckpointEvidence, GitAdapterError> {
        if request.require_no_remote {
            self.assert_no_remote(GitStatusRequest {
                workspace_path: request.workspace_path.clone(),
            })?;
        }
        let mut manifest_material = request.message.clone();
        for path in &request.included_paths {
            let bytes = fs::read(request.workspace_path.join(path))?;
            manifest_material.push_str(path);
            manifest_material.push_str(&fake_digest_bytes(&bytes));
        }
        let manifest_sha256 = fake_digest(&manifest_material);
        Ok(CheckpointEvidence {
            checkpoint_id: format!("checkpoint_{}", &manifest_sha256[..12]),
            tree_digest: fake_digest(&request.included_paths.join("\n")),
            included_paths: request.included_paths,
            manifest_sha256,
            audit_event_id: "audit_git_checkpoint_fake_local".to_string(),
        })
    }

    fn assert_no_remote(
        &self,
        request: GitStatusRequest,
    ) -> Result<NoRemoteEvidence, GitAdapterError> {
        let status = self.status(request)?;
        if status.remote_urls.is_empty() {
            Ok(NoRemoteEvidence { remote_count: 0 })
        } else {
            Err(GitAdapterError::new("EDUOPS_GATE_REMOTE_URL_PRESENT"))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitLocalWorkspaceRequest {
    pub workspace_path: PathBuf,
    pub fixture_template_path: Option<PathBuf>,
    pub adapter_mode: String,
    pub live_external_action: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitWorkspaceEvidence {
    pub workspace_path: PathBuf,
    pub head_ref: String,
    pub remote_count: u32,
    pub external_side_effect_made: bool,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStatusRequest {
    pub workspace_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStatusEvidence {
    pub changed_paths: Vec<String>,
    pub untracked_paths: Vec<String>,
    pub remote_urls: Vec<String>,
    pub status_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointRequest {
    pub workspace_path: PathBuf,
    pub message: String,
    pub included_paths: Vec<String>,
    pub require_no_remote: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointEvidence {
    pub checkpoint_id: String,
    pub tree_digest: String,
    pub included_paths: Vec<String>,
    pub manifest_sha256: String,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoRemoteEvidence {
    pub remote_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitAdapterError {
    pub code: String,
    pub message: String,
}

impl GitAdapterError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            message: code.clone(),
            code,
        }
    }
}

impl From<std::io::Error> for GitAdapterError {
    fn from(value: std::io::Error) -> Self {
        Self {
            code: "EDUOPS_IO_GIT_FAKE_LOCAL".to_string(),
            message: value.to_string(),
        }
    }
}

fn fake_digest(value: &str) -> String {
    fake_digest_bytes(value.as_bytes())
}

fn fake_digest_bytes(bytes: &[u8]) -> String {
    let mut out = String::new();
    for salt in 0_u8..4 {
        let mut hasher = DefaultHasher::new();
        salt.hash(&mut hasher);
        bytes.hash(&mut hasher);
        out.push_str(&format!("{:016x}", hasher.finish()));
    }
    out
}
