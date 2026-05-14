#![forbid(unsafe_code)]

pub trait StorageAdapter {
    fn adapter_id(&self) -> &'static str;
}

pub struct NoopStorageAdapter;

impl StorageAdapter for NoopStorageAdapter {
    fn adapter_id(&self) -> &'static str {
        "noop-storage"
    }
}
