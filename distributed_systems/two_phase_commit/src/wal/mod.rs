pub mod file;
pub mod memory;


pub use file::FileWal;
pub use memory::InMemoryWal;


use std::io;

use crate::types::WalRecord

pub trait Wal{
    fn append(&mut self, record: WalRecord, sync: bool) -> io::Result<()>;
    fn read_all(&self) -> io::Result<Vec<WalRecord>>;
}


const TAG_BEGIN_COMMIT : u8 = 1;
const TAG_GLOBAL_COMMIT: u8 = 2;
const TAG_GLOBAL_ABORT: u8 = 3;
const TAG_END: u8 = 4;
const TAG_PREPARED: u8 = 5;
const TAG_COMMITTED: u8 = 6;
const TAG_ABORTED: u8 = 6;


