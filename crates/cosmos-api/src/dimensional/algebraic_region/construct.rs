use crate::{CancellationToken, Error, ErrorCode, ErrorStage, Point, Result};
use cosmos_region_boundary_checker::{DiskOffsetAdmission, PublishedAlgebraicRegion};
use core::{cmp::Ordering, mem::size_of};

/// @brief 将单圈凸输入规范成以最小字典序角点起始的逆时针循环。
/// @pre 原环已按 P0 点与出现数准入，两端隐式闭合。
/// @post 只保留严格转角。同向共线细分不影响发布的精确边界。有外扩半径时签发外扩依据。
/// @complexity N 为原输入点数，M 为合并后的点数。时间 O(N)，动态空间 O(M)。
pub(crate) fn publish(
    vertices: &[Point], offset_radius_nm: Option<u32>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedAlgebraicRegion> {
    let control = size_of::<(
        [Ring<'_>; 2], [Point; 12], [[i64; 2]; 8], [usize; 16],
        [CancellationToken<'_>; 6], [Result<()>; 5], [Result<PublishedAlgebraicRegion>; 3],
    )>() as u64;
    let control = control.checked_add(outer).ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let admission = match offset_radius_nm {
        Some(radius) => DiskOffsetAdmission::new(vertices, radius, cancel, control)?,
        None => DiskOffsetAdmission::zero_inset(vertices, cancel, control)?,
    };
    let result = construct(vertices, &admission, cancel);
    if result.is_err() { admission.seal_failure()?; }
    result
}

fn construct(
    vertices: &[Point], admission: &DiskOffsetAdmission<'_>, cancel: CancellationToken<'_>,
) -> Result<PublishedAlgebraicRegion> {
    let mut start = 0;
    for (i, p) in vertices.iter().enumerate() {
        observe(cancel)?;
        if (p.x(), p.y()) < (vertices[start].x(), vertices[start].y()) { start = i; }
    }
    let mut ring = Ring { vertices, start, step: 1 };
    let sense = cross(ring.incoming(0), ring.outgoing(0));
    if sense == 0 { return Err(invalid()); }
    if sense < 0 { ring.step = vertices.len() - 1; }

    let mut count = 0;
    let mut wrapped = false;
    for i in 0..vertices.len() {
        observe(cancel)?;
        let before = ring.incoming(i);
        let after = ring.outgoing(i);
        if before == [0, 0] || after == [0, 0] { return Err(invalid()); }
        match cross(before, after).cmp(&0) {
            Ordering::Less => return Err(invalid()),
            Ordering::Equal if dot(before, after) <= 0 => return Err(invalid()),
            Ordering::Equal => {},
            Ordering::Greater => {
                count += 1;
                // 正转小于 π。按固定半平面顺序，跨过方向圆切点恰好一次
                // 才是一次完整绕行。只有正转仍可能得到绕行两次的星形。
                if half(before) > half(after) {
                    if wrapped { return Err(invalid()); }
                    wrapped = true;
                }
            }
        }
    }
    if !wrapped || count < 3 { return Err(invalid()); }
    let mut candidate = admission.candidate(count)?;
    for i in 0..vertices.len() {
        observe(cancel)?;
        if cross(ring.incoming(i), ring.outgoing(i)) > 0 {
            candidate.append(ring.at(i))?;
        }
    }
    candidate.verify_and_publish()
}

struct Ring<'a> {
    vertices: &'a [Point],
    start: usize,
    step: usize,
}

impl Ring<'_> {
    fn at(&self, index: usize) -> Point {
        // 准入至多一千万点，Windows x64 上乘积与和远小于 usize::MAX。
        self.vertices[(self.start + index * self.step) % self.vertices.len()]
    }

    fn incoming(&self, index: usize) -> [i64; 2] {
        diff(self.at(index + self.vertices.len() - 1), self.at(index))
    }

    fn outgoing(&self, index: usize) -> [i64; 2] { diff(self.at(index), self.at(index + 1)) }
}

fn half([x, y]: [i64; 2]) -> bool { y < 0 || (y == 0 && x < 0) }

fn diff(a: Point, b: Point) -> [i64; 2] {
    [i64::from(b.x()) - i64::from(a.x()), i64::from(b.y()) - i64::from(a.y())]
}

// 两轴位移均在 ±2×10⁹ 内，乘积的和或差至多 8×10¹⁸。
fn cross([a, b]: [i64; 2], [c, d]: [i64; 2]) -> i64 { a * d - b * c }
fn dot([a, b]: [i64; 2], [c, d]: [i64; 2]) -> i64 { a * c + b * d }

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

fn invalid() -> Error {
    Error { code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation), input_index: None }
}
