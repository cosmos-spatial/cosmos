use core::cell::Cell;
use cosmos_foundation::{Error,ErrorCode,Result};
use super::super::arithmetic::{s,sum};
use super::super::super::observation::Trace;
pub(super) const fn entry()->Option<u64>{sum(&[(1,s::<Cell<Trace>>()),(1,s::<&Cell<Trace>>() )])}
pub(super) const fn terminal()->Option<u64>{sum(&[(1,s::<&Cell<Trace>>()),(2,s::<()>() )])}
pub(super) const fn query()->Option<u64>{sum(&[(2,s::<Result<u64>>()),(4,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<Error>()),(1,s::<ErrorCode>() )])}
