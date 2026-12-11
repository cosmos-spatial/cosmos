//! 八个实际视图的独立宽尺寸表；不复用生产 declaration/M 展开器。
use cosmos_foundation::{CancellationToken,Error,Result};
use cosmos_graph_checker::PreparedDirectedRenumberedGraph;
use cosmos_graph_schema::*;
use cosmos_index::Domain;
use cosmos_runtime::ResourceLedger;
use super::{size as s,add};

pub(super) fn frame() -> u128 {
    add(&[
        s::<&[u64]>(),s::<&[u64]>(),s::<&ResourceLedger>(),s::<CancellationToken>(),s::<&[u64]>(),s::<&[u8]>(),
        s::<Result<DirectedGraphSource>>(),s::<DirectedGraphSource>(),s::<DirectedGraphSource>(),s::<Error>(),s::<&DirectedGraphSource>(),
        s::<Domain<OriginalSourceKind>>(),s::<&Domain<OriginalSourceKind>>(),
        s::<Result<VertexU64PropertyView>>(),s::<VertexU64PropertyView>(),s::<VertexU64PropertyView>(),s::<Error>(),s::<&VertexU64PropertyView>(),
        s::<Result<PartialVertexU64PropertyView>>(),s::<PartialVertexU64PropertyView>(),s::<PartialVertexU64PropertyView>(),s::<Error>(),s::<&PartialVertexU64PropertyView>(),
        s::<Result<EdgeU64PropertyView>>(),s::<EdgeU64PropertyView>(),s::<EdgeU64PropertyView>(),s::<Error>(),s::<&EdgeU64PropertyView>(),
        s::<Result<PartialEdgeU64PropertyView>>(),s::<PartialEdgeU64PropertyView>(),s::<PartialEdgeU64PropertyView>(),s::<Error>(),s::<&PartialEdgeU64PropertyView>(),
        s::<Result<VertexOriginsView>>(),s::<VertexOriginsView>(),s::<VertexOriginsView>(),s::<Error>(),s::<&VertexOriginsView>(),
        s::<Result<EdgeOriginsView>>(),s::<EdgeOriginsView>(),s::<EdgeOriginsView>(),s::<Error>(),s::<&EdgeOriginsView>(),
        s::<Result<EdgeVertexReferenceView>>(),s::<EdgeVertexReferenceView>(),s::<EdgeVertexReferenceView>(),s::<Error>(),s::<&EdgeVertexReferenceView>(),
        s::<Result<PartialVertexEdgeReferenceView>>(),s::<PartialVertexEdgeReferenceView>(),s::<PartialVertexEdgeReferenceView>(),s::<Error>(),s::<&PartialVertexEdgeReferenceView>(),
        s::<Result<DirectedRenumberingRequest>>(),s::<DirectedRenumberingRequest>(),s::<DirectedRenumberingRequest>(),s::<Error>(),s::<&DirectedRenumberingRequest>(),
        s::<Result<PreparedDirectedRenumberedGraph>>(),s::<Result<PreparedDirectedRenumberedGraph>>(),
    ])
}
