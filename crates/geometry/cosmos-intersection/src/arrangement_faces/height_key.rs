use cosmos_numeric::QuadraticBranch;

/// 纵坐标由已有顶点或真实圆载体的上下极值给出。没有新几何所有权。
#[derive(Clone, Copy)]
pub(super) enum HeightKey {
    Vertex(usize),
    Extremum(usize, QuadraticBranch),
}
