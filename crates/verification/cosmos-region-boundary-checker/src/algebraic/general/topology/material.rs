use super::Coverage;
use crate::algebraic::general::{buffer::filled,events::Arrangement};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_runtime::{BudgetedScratch,ResourceLedger};

/// @brief 从已检的环序与覆盖标记，逐个真实材料扇区核出入边配对。
/// @post 某个材料扇区从外转内的半边，恰为其从内转外半边的反向半边之真正后继。
/// @complexity V 为顶点数，H 为半边数。O(V+H) 时间和 O(H) 独占标记。
pub(in crate::algebraic::general) fn verify_successors<'l,const N:usize>(
    arrangement:&Arrangement<'_>,coverage:&Coverage<'_,N>,ledger:&'l ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<BudgetedScratch<'l,usize>> {
    let halves=arrangement.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
    let mut result=filled(ledger,halves,usize::MAX,cancel)?;
    for vertex in 0..arrangement.vertices.len() {
        observe(cancel)?;
        let ring=coverage.rotation.ring(vertex);
        let mut outside=None;
        for (i,&h) in ring.iter().enumerate() {
            observe(cancel)?;
            if !coverage.material(h^1) {
                outside=Some(i);
                break;
            }
        }
        let Some(start)=outside else {
            for &h in ring {
                observe(cancel)?;
                require(coverage.material(h))?;
            }
            continue;
        };
        let mut inside=false;
        let mut entry=None;
        for &h in ring[start..].iter().chain(&ring[..start]) {
            observe(cancel)?;
            let left=coverage.material(h);
            require(inside==coverage.material(h^1))?;
            if inside!=left {
                if left {
                    require(entry.is_none())?;
                    entry=Some(h);
                } else {
                    result.as_mut_slice()[h^1]=entry.take().ok_or_else(rejected)?;
                }
            }
            inside=left;
        }
        require(!inside && entry.is_none())?;
    }
    Ok(result)
}
