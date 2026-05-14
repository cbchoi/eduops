#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::PathBuf;

use eduops_domain::Course;

pub trait StorageAdapter {
    fn adapter_id(&self) -> &'static str;

    fn open_workspace(
        &self,
        request: OpenWorkspaceRequest,
    ) -> Result<WorkspaceEvidence, StorageError>;

    fn save_course(&self, request: SaveCourseRequest) -> Result<PersistenceEvidence, StorageError>;

    fn load_course(&self, request: LoadCourseRequest) -> Result<CourseSnapshot, StorageError>;
}

pub struct NoopStorageAdapter;

impl StorageAdapter for NoopStorageAdapter {
    fn adapter_id(&self) -> &'static str {
        "noop-storage"
    }

    fn open_workspace(
        &self,
        _request: OpenWorkspaceRequest,
    ) -> Result<WorkspaceEvidence, StorageError> {
        Err(StorageError::new("EDUOPS_IO_STORAGE_NOOP"))
    }

    fn save_course(
        &self,
        _request: SaveCourseRequest,
    ) -> Result<PersistenceEvidence, StorageError> {
        Err(StorageError::new("EDUOPS_IO_STORAGE_NOOP"))
    }

    fn load_course(&self, _request: LoadCourseRequest) -> Result<CourseSnapshot, StorageError> {
        Err(StorageError::new("EDUOPS_IO_STORAGE_NOOP"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenWorkspaceRequest {
    pub workspace_root: PathBuf,
    pub schema_version: String,
    pub adapter_mode: String,
    pub live_external_action: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceEvidence {
    pub workspace_root: PathBuf,
    pub created: bool,
    pub schema_version: String,
    pub manifest_path: PathBuf,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveCourseRequest {
    pub course_id: String,
    pub course: Course,
    pub expected_schema_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistenceEvidence {
    pub path: PathBuf,
    pub sha256: String,
    pub bytes_written: u64,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadCourseRequest {
    pub course_id: String,
    pub expected_schema_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseSnapshot {
    pub course_id: String,
    pub schema_version: String,
    pub sha256: String,
    pub loaded_at_utc: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageError {
    pub code: String,
    pub message: String,
}

impl StorageError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            message: code.clone(),
            code,
        }
    }
}

impl From<io::Error> for StorageError {
    fn from(value: io::Error) -> Self {
        Self {
            code: "EDUOPS_IO_STORAGE_FILESYSTEM".to_string(),
            message: value.to_string(),
        }
    }
}

#[derive(Debug, Default)]
pub struct LocalStorageAdapter {
    workspace_root: RefCell<Option<PathBuf>>,
}

impl StorageAdapter for LocalStorageAdapter {
    fn adapter_id(&self) -> &'static str {
        "local-storage"
    }

    fn open_workspace(
        &self,
        request: OpenWorkspaceRequest,
    ) -> Result<WorkspaceEvidence, StorageError> {
        if request.live_external_action || request.adapter_mode != "local" {
            return Err(StorageError::new("EDUOPS_GATE_LOCAL_STORAGE_ONLY"));
        }

        let created = !request.workspace_root.exists();
        fs::create_dir_all(request.workspace_root.join("courses"))?;
        let manifest_path = request.workspace_root.join("storage-manifest.txt");
        fs::write(
            &manifest_path,
            format!(
                "schema_version={}\nadapter_mode=local\nlive_external_action=false\n",
                request.schema_version
            ),
        )?;
        *self.workspace_root.borrow_mut() = Some(request.workspace_root.clone());

        Ok(WorkspaceEvidence {
            workspace_root: request.workspace_root,
            created,
            schema_version: request.schema_version,
            manifest_path,
            audit_event_id: "audit_storage_open_workspace".to_string(),
        })
    }

    fn save_course(&self, request: SaveCourseRequest) -> Result<PersistenceEvidence, StorageError> {
        if request.course.schema_version != request.expected_schema_version {
            return Err(StorageError::new("EDUOPS_VALIDATION_COURSE_SCHEMA"));
        }
        let root = self.workspace_root()?;
        let path = root
            .join("courses")
            .join(format!("{}.course", request.course_id));
        let content = serialize_course(&request.course);
        fs::write(&path, content.as_bytes())?;
        Ok(PersistenceEvidence {
            path,
            sha256: sha256_hex(content.as_bytes()),
            bytes_written: content.len() as u64,
            audit_event_id: format!("audit_storage_save_course_{}", request.course_id),
        })
    }

    fn load_course(&self, request: LoadCourseRequest) -> Result<CourseSnapshot, StorageError> {
        let root = self.workspace_root()?;
        let path = root
            .join("courses")
            .join(format!("{}.course", request.course_id));
        let content = fs::read_to_string(path)?;
        let schema_version = read_field(&content, "schema_version")
            .ok_or_else(|| StorageError::new("EDUOPS_VALIDATION_COURSE_SCHEMA"))?;
        if schema_version != request.expected_schema_version {
            return Err(StorageError::new("EDUOPS_VALIDATION_COURSE_SCHEMA"));
        }
        Ok(CourseSnapshot {
            course_id: request.course_id,
            schema_version,
            sha256: sha256_hex(content.as_bytes()),
            loaded_at_utc: "1970-01-01T00:00:00Z".to_string(),
        })
    }
}

impl LocalStorageAdapter {
    fn workspace_root(&self) -> Result<PathBuf, StorageError> {
        self.workspace_root
            .borrow()
            .clone()
            .ok_or_else(|| StorageError::new("EDUOPS_STATE_WORKSPACE_NOT_OPEN"))
    }
}

fn serialize_course(course: &Course) -> String {
    [
        ("course_id", course.course_id.as_str()),
        ("schema_version", course.schema_version.as_str()),
        ("code", course.code.as_str()),
        ("title", course.title.as_str()),
        ("term", course.term.as_str()),
        ("locale", course.locale.as_str()),
        ("timezone", course.timezone.as_str()),
        ("repository_root", course.repository_root.as_str()),
    ]
    .into_iter()
    .map(|(key, value)| format!("{key}={value}\n"))
    .collect()
}

fn read_field(content: &str, field: &str) -> Option<String> {
    content
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{field}=")).map(str::to_string))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = sha256(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    const H0: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let bit_len = (bytes.len() as u64) * 8;
    let mut padded = bytes.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut h = H0;
    for chunk in padded.chunks(64) {
        let mut w = [0_u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            let j = i * 4;
            *word = u32::from_be_bytes([chunk[j], chunk[j + 1], chunk[j + 2], chunk[j + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(value);
        }
    }

    let mut out = [0_u8; 32];
    for (chunk, value) in out.chunks_mut(4).zip(h) {
        chunk.copy_from_slice(&value.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::sha256_hex;

    #[test]
    fn sha256_matches_empty_string_vector() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
