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

//crc checksum
pub fn crc32(data: &[u8])->u32{
    
    let mut crc: u32 = 0xFFFF_FFFF;

    for &byte in data {
        
        crc ^= u32::from(byte);

        for _ in 0..8{
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8*_8320;
            }else {
                crc >>= 1;
            }
        }
    }
    !crc
}


pub(crate) fn encode_record(record: &WalRecord)->io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    
    match record {
        WalRecord::BeginCommit(id) => {
            buf.push(TAG_BEGIN_COMMIT);
            buf.extend_from_slice(&id.to_be_bytes());
        }
        WalRecord::GlobalCommit(id) => {
            buf.push(TAG_GLOBAL_COMMIT);
            buf.extend_from_slice(&id.to_be_bytes());
        }
        WalRecord::GlobalAbort(id) => {
            buf.push(TAG_GLOBAL_ABORT);
            buf.extend_from_slice(&id.to_be_bytes());
        }
        WalRecord::End(id) => {
            buf.push(TAG_END);
            buf.extend_from_slice(&id.to_be_bytes());
        }
        WalRecord::Prepared {txn_id, key, value} => {
            buf.push(TAG_PREPARED)
            buf.extend_from_slice(&txn_id.to_be_bytes());

            write_string(&mut buf, key);
            write_string(&mut buf, value);
        }
    }
    Ok(buf)
}


fn write_string(buf: &mut Vec<u8>, s: &str) -> io::Result<()> {
    let len = u32::try_from(s.len()).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "string exceeds u32::MAX"))?;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(s.as_bytes());
    Ok(())
}

pub(crate) fn decode_record(bytes: &[u8]) -> io::Result<WalRecord> {
    let mut cursor = 0usize;
    let tag = read_u8(bytes,&mut cursor)?;
    let record = match tag {
        TAG_BEGIN_COMMIT => WalRecord::BeginCommit(read_u64(bytes, &mut cursor)?),
        TAG_GLOBAL_COMMIT => WalRecord::GlobalCommit(read_u64(bytes, &mut cursor)?),
        TAG_GLOBAL_ABORT => WalRecord::GlobalAbort(read_u64(bytes, &mut cursor)?),
        TAG_END => WalRecord::End(read_u64(bytes, &mut cursor)?),
        TAG_PREPARED => {
            let txn_id = read_u64(bytes, &mut cursor)?;
            let key = read_string(bytes, &mut cursor)?;
            let value = read_string(bytes, &mut cursor)?;
            WalRecord::Prepared { txn_id, key, value }
        }
        TAG_COMMITTED => WalRecord::Committed(read_u64(bytes, &mut cursor)?),
        TAG_ABORTED => WalRecord::Aborted(read_u64(bytes, &mut cursor)?),
        other => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unknown WAL record tag: {other}"),
            ));
        }
    };

    // Reject frames whose payload contains unexpected extra bytes.
    if cursor != bytes.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "trailing bytes inside WAL record payload",
        ));
    }
    Ok(record)
}



fn read_slice<'a>(bytes: &'a [u8],cursor: &mut usize,len: usize) -> io::Result<&'a [u8]> {
    let end = cursor.checked_add(len).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData,"Wal offset overflow"))?
    let slice = bytes.get(*cursor..end).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Unexpected end of the record"))?;
    *cursor = end;
    Ok(slice)
}

fn read_u8(bytes: &[u8], cursor: &mut usize) -> io::Result<u8>{
    Ok(read_slice(bytes,cursor,1)?[0]);
}

fn read_u32(bytes: &[u8],cursor: &mut usize) -> io::Result<u32> {
    let raw:[u8;4] = read_slice(bytes,cursor,4)?.try_into().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid u32 width"))?;
    Ok(u32::from_be_bytes(raw))
}

fn read_u64(bytes: &[u8],cursor: &mut usize)-> io::Result<u64>{
    let raw: [u8; 8] = read_slice(bytes,cursor,8)?
                        .try_into().map_err(|_| io:Error::new(io::ErrorKind::InvalidData, "invalid u64 width"));
                    Ok(u64::from_be_bytes(raw))
}


fn read_string(bytes: &[u8], cursor: &mut usize) -> io::Result<String> {
    let len_u32 = read_u32(bytes,cursor)?;
    let len = usize::try_from(len_u32).map_err(|e| io::Error::new(io::ErrorKind::InvalidData,e))?;
    let raw = read_slice(bytes,cursor,len)?;
    String::from_utf8(raw.to_vec()).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
