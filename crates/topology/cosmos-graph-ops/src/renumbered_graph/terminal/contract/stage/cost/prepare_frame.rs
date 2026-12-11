//! Source/R、八视图、Request 全部实际完整类型；空片不消除控制对象。
use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_checker::PreparedDirectedRenumberedGraph;
use cosmos_graph_schema::*;
use cosmos_index::Domain;
use cosmos_runtime::ResourceLedger;
use super::{s,sum};

const fn declaration<T>() -> Option<u64> {
    sum(&[(1,s::<Result<T>>()),(2,s::<T>()),(1,s::<Error>()),(1,s::<&T>())])
}

pub(super) const fn prepare() -> Option<u64> {
    sum(&[
        (2,s::<&[u64]>()),(1,s::<&ResourceLedger>()),(1,s::<CancellationToken>()),
        (1,s::<&[u64]>()),(1,s::<&[u8]>()),
        (1,declaration::<DirectedGraphSource>()),(1,s::<Domain<OriginalSourceKind>>()),(1,s::<&Domain<OriginalSourceKind>>()),
        (1,declaration::<VertexU64PropertyView>()),(1,declaration::<PartialVertexU64PropertyView>()),
        (1,declaration::<EdgeU64PropertyView>()),(1,declaration::<PartialEdgeU64PropertyView>()),
        (1,declaration::<VertexOriginsView>()),(1,declaration::<EdgeOriginsView>()),
        (1,declaration::<EdgeVertexReferenceView>()),(1,declaration::<PartialVertexEdgeReferenceView>()),
        (1,declaration::<DirectedRenumberingRequest>()),(2,s::<Result<PreparedDirectedRenumberedGraph>>()),
    ])
}
