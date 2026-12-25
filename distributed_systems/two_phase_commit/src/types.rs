use std::error::Error;
use std::fmt;

pub type TxnId = u64;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Vote{
    Yes,
    No,
}


#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Decision{
    Commit,
    Abort,
}


#[derive(Debug,Clone,PartialEq,Eq)]
pub enum WalRecord{
    BeginCommit(TxnId),
    GlobalCommit(TxnId),
    GlobalAbort(TxnId),
    End(TxnId),
    Prepared {
        txn_id: TxnId,
        key: String,
        value: String
    }
    Committed(TxnId),
    Aborted(TxnId),
}

#[derive(Debug,Clone, PartialEq,Eq)]
pub enum RpcError {
    Timeout,
    Disconnected,
    Internal(String)
}


impl fmt::Display for RpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>)->fmt::Result {
        match self {
            Self::Timeout => write!(f, "RPC timed out"),
            Self::Disconnected => write!(f,"participant disconnected");
            Self::Internal(msg) => write!(f, "participant internal error: {msg}");
        }
    }
}

impl Error for RpcError {}