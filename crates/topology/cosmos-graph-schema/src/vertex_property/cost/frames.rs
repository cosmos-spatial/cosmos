//! 十四生产父帧，完整参数/具名局部/分支/返回与传播Error均保留。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_index::{Domain, Position};
use crate::{DirectedGraphSource, VertexKind, VertexU64PropertyView, PartialVertexU64PropertyView};
use super::arithmetic::{size as s, sum};

type Source = DirectedGraphSource<'static>;
type D = Domain<VertexKind>;
type VP = Position<'static, VertexKind>;
type Full = VertexU64PropertyView<'static, 'static, 'static>;
type Partial = PartialVertexU64PropertyView<'static, 'static, 'static, 'static>;

pub(super) const fn full_construct() -> Option<u64> {
    sum(&[(1,s::<&Source>()),(1,s::<&[u64]>()),(1,s::<CancellationToken<'_>>()),(1,s::<Result<()>>()),
        (1,s::<&D>()),(1,s::<u64>()),(1,s::<Result<usize>>()),(2,s::<usize>()),(1,s::<bool>()),
        (1,s::<Full>()),(1,s::<Error>()),(1,s::<Result<Full>>())])
}
pub(super) const fn partial_construct() -> Option<u64> {
    sum(&[(1,s::<&Source>()),(1,s::<&[u8]>()),(1,s::<&[u64]>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(1,s::<&D>()),(1,s::<u64>()),(1,s::<Result<usize>>()),(4,s::<usize>()),
        (2,s::<bool>()),(1,s::<Result<bool>>()),(1,s::<Partial>()),(1,s::<Error>()),(1,s::<Result<Partial>>())])
}
pub(super) use crate::property_presence::cost::{presence_step,presence_read,u8_len,u8_get};
pub(super) const fn source_pair() -> Option<u64> {
    sum(&[(2,s::<&Source>()),(2,s::<&D>()),(2,s::<*const D>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn full_check_source() -> Option<u64> { sum(&[(1,s::<&Full>()),(2,s::<&Source>()),(1,s::<Result<()>>())]) }
pub(super) const fn partial_check_source() -> Option<u64> { sum(&[(1,s::<&Partial>()),(2,s::<&Source>()),(1,s::<Result<()>>())]) }
pub(super) const fn full_len() -> Option<u64> { sum(&[(1,s::<&Full>()),(1,s::<&Source>()),(1,s::<&D>()),(1,s::<u64>())]) }
pub(super) const fn partial_len() -> Option<u64> { sum(&[(1,s::<&Partial>()),(1,s::<&Source>()),(1,s::<&D>()),(1,s::<u64>())]) }
pub(super) const fn full_read() -> Option<u64> {
    sum(&[(1,s::<&Full>()),(1,s::<VP>()),(1,s::<&Source>()),(1,s::<&D>()),(2,s::<Result<u64>>()),
        (1,s::<u64>()),(1,s::<Result<usize>>()),(1,s::<usize>()),(1,s::<Error>())])
}
pub(super) const fn partial_read() -> Option<u64> {
    sum(&[(1,s::<&Partial>()),(1,s::<VP>()),(1,s::<&Source>()),(1,s::<&D>()),(2,s::<Result<u64>>()),
        (2,s::<u64>()),(1,s::<Result<usize>>()),(1,s::<usize>()),(1,s::<Result<u8>>()),(1,s::<u8>()),
        (1,s::<Option<u64>>()),(1,s::<Error>()),(1,s::<Result<Option<u64>>>())])
}
pub(crate) const fn query() -> Option<u64> {
    sum(&[(2,s::<Result<u64>>()),(1,s::<Option<u64>>()),(2,s::<u64>()),(2,s::<Error>())])
}
