//! 从逐原片绑定的真实经过反查九格。此处不依赖生产的顶点环聚合或逐格取最大值。
use super::{CancellationToken, D::{Area, Curve, Empty, Point}, RegionRelation, ResourceLedger, Result};
use crate::algebraic::general::{buffer::filled, events::Arrangement, topology::Coverage};
use crate::error::{capacity_error, observe, rejected, require};

/// @pre 两份已发布规范边界在每条开原子上分别至多经过一次。总净差已从方向独立核对。
/// @post 双界的孤立公共点由端点角色见证。单界落在另一开集的点必有邻近的同格边段。
/// @complexity O(V+E+P) 时间，两张同账的逐点与逐原子角色表。
pub(super) fn verify(
    a: &Arrangement<'_>, coverage: &Coverage<'_, 2>, split: usize, result: RegionRelation,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let n = a.atoms.len();
    n.checked_mul(2).ok_or_else(capacity_error)?;
    let mut roles = filled(ledger, n, 0u8, cancel)?;
    let mut vertices = filled(ledger, a.vertices.len(), 0u8, cancel)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        let bit = if pass.fragment < split { 1 } else { 2 };
        let role = &mut roles.as_mut_slice()[pass.atom];
        require(*role & bit == 0)?;
        *role |= bit;
    }

    // 内、界、外固定为 0、1、2。单侧经过时，对侧恒定的一位同时确定两个相邻开面。
    let mut want = [[Empty; 3]; 3];
    want[2][2] = Area;
    for (i, atom) in a.atoms.as_slice().iter().enumerate() {
        observe(cancel)?;
        let mask = roles.as_slice()[i];
        for v in atom.ends { vertices.as_mut_slice()[v] |= mask; }
        match mask {
            1 => {
                require(matches!(atom.delta, -1 | 1))?;
                let col = if coverage.scores(2*i)[1] == 1 { 0 } else { 2 };
                want[1][col] = Curve;
                want[0][col] = Area;
                want[2][col] = Area;
            }
            2 => {
                require(matches!(atom.delta, -1 | 1))?;
                let row = if coverage.scores(2*i)[0] == 1 { 0 } else { 2 };
                want[row] = [Area,Curve,Area];
            }
            3 => {
                want[1][1] = Curve;
                // 总净差为零时，两边各占一个开面。同向时两者共同覆盖同一个开面。
                match atom.delta {
                    0 => { want[0][2] = Area; want[2][0] = Area; }
                    -2 | 2 => want[0][0] = Area,
                    _ => return Err(rejected()),
                }
            }
            _ => return Err(rejected()),
        }
    }
    if want[1][1] == Empty {
        for &role in vertices.as_slice() {
            observe(cancel)?;
            if role == 3 { want[1][1] = Point; break; }
        }
    }
    require(result.cells == want)
}
