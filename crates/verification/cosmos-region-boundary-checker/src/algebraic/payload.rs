use super::{AlgebraicArc, AlgebraicBoundaryPiece, AlgebraicCoordinate, AlgebraicPoint, AlgebraicSegment};
use cosmos_intersection::ArcDirection;
use cosmos_pointset_checker::Point;

/// 冻结词保存规范特征点的带符号坐标位模式。读取边界只需相邻词及半径。
#[derive(Clone, Copy)]
pub(super) struct Payload<'a> {
    pub(super) vertices: &'a [u64],
    pub(super) radius: u32,
}

pub(super) fn pack(point: Point) -> u64 {
    (u64::from(point.x() as u32) << 32) | u64::from(point.y() as u32)
}

fn unpack(word: u64) -> [i32; 2] { [(word >> 32) as i32, word as i32] }

impl Payload<'_> {
    pub(super) fn vertex(self, index: usize) -> Option<[i32; 2]> {
        self.vertices.get(index).copied().map(unpack)
    }

    pub(super) fn piece_count(self) -> usize {
        self.vertices.len() * if self.radius == 0 { 1 } else { 2 }
    }

    /// @brief 按已检循环目录展开单条线段或圆弧的真实符号参数。
    /// @pre 规范特征点为精确 P0，调用方只用冻结载荷或独立检查中的候选。
    /// @post 线段与圆弧依次相接。材料在左，闭合后继为下一编号。
    /// @complexity O(1) 固定宽整数运算及辅助空间，无动态分配。
    pub(super) fn piece(self, index: usize) -> Option<AlgebraicBoundaryPiece> {
        if index >= self.piece_count() { return None; }
        let edge = if self.radius == 0 { index } else { index / 2 };
        if self.radius == 0 || index % 2 == 0 {
            let [(x, y), (u, v)] = self.edge_vertices(edge);
            let [a, b] = normal((x, y), (u, v));
            let d = norm_squared([a, b]);
            let r = i128::from(self.radius);
            return Some(AlgebraicBoundaryPiece::Segment(AlgebraicSegment::new(
                [a, b].map(AlgebraicCoordinate::integer),
                AlgebraicCoordinate::expression(a * x + b * y, r * i128::from(d), d),
                self.shifted_edge(edge),
            )));
        }
        let next = (edge + 1) % self.vertices.len();
        let [_, (x, y)] = self.edge_vertices(edge);
        Some(AlgebraicBoundaryPiece::Arc(AlgebraicArc::new(
            AlgebraicPoint::new(AlgebraicCoordinate::integer(x), AlgebraicCoordinate::integer(y)),
            AlgebraicCoordinate::integer(i64::from(self.radius)),
            [self.shifted_edge(edge)[1], self.shifted_edge(next)[0]],
            ArcDirection::Counterclockwise,
        )))
    }

    fn edge_vertices(self, edge: usize) -> [(i64, i64); 2] {
        [edge, (edge + 1) % self.vertices.len()].map(|index| {
            let [x, y] = unpack(self.vertices[index]);
            (i64::from(x), i64::from(y))
        })
    }

    fn shifted_edge(self, edge: usize) -> [AlgebraicPoint; 2] {
        let [start, end] = self.edge_vertices(edge);
        let [a, b] = normal(start, end);
        let d = norm_squared([a, b]);
        let r = i128::from(self.radius);
        [start, end].map(|(x, y)| AlgebraicPoint::new(
            AlgebraicCoordinate::expression(x, r * i128::from(a), d),
            AlgebraicCoordinate::expression(y, r * i128::from(b), d),
        ))
    }
}

fn normal((x, y): (i64, i64), (u, v): (i64, i64)) -> [i64; 2] { [v - y, x - u] }

// P0 两轴位移各至多 2×10⁹，平方和至多 8×10¹⁸。
fn norm_squared([a, b]: [i64; 2]) -> u64 { (a * a + b * b) as u64 }
