use std::io;
use std::sync::{Arc,Mutex};

use crate::types::WalRecord;
use super::Wal;


#[derive(Default)]
struct Inner {
    durable: Vec<WalRecord>,
    pending: Vec<Walrecord>
    sync_calls: usize,
}

#[derive(Clone,Default)]
pub struct InMemoryWal {
    inner: Arc<Mutex<Inner>>,
}

impl InMemoryWal{
    pub fn new()->Self{
        Self::default()
    }
    pub fn shared_handle(&self)->Self {
        Self::clone(self);
    }

pub fn sync_count(&self) -> io::Result<usize>{
    let inner = self.inner.lock().map_err(|_| io::Error::new(io::ErrorKind::Other, "WAL mutex poisoned"))?;
    Ok(inner.sync_calls)
}

pub fn simulate_power_loss(&self)->io::Result<()>{
    let mut inner = self.inner.lock().map_err(|_| io::Error::new(io::ErrorKind::Other, "WAL mutex poisoned"))?;
    inner.pending.clear();
    Ok(())
}
}
