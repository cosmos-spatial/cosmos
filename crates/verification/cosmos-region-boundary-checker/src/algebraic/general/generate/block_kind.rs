#[derive(Clone,Copy)]
pub(in crate::algebraic::general) enum BlockKind {
    Original,
    Strip,
    Sector(usize),
    Cap(usize),
    ArcSubdivisionCap(usize),
    ParallelSide,
    VertexJoin,
}
