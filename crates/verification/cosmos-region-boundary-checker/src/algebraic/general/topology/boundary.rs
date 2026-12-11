use super::Coverage;
use crate::algebraic::general::{buffer::{Buffer,filled},events::Arrangement};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_runtime::ResourceLedger;

#[derive(Clone,Copy)]
pub(in crate::algebraic::general) struct BoundaryEdge {
    pub(in crate::algebraic::general) half: usize,
    pub(in crate::algebraic::general) successor: usize,
    pub(in crate::algebraic::general) walk: usize,
}

pub(in crate::algebraic::general) struct Boundary<'l> {
    pub(in crate::algebraic::general) edges: Buffer<'l,BoundaryEdge>,
    pub(in crate::algebraic::general) walk_count: usize,
}

impl<'l> Boundary<'l> {
    /// @brief 沿材料扇区配对真值跳变半边，输出定向游走。
    /// @post 每个选中半边恰好一次，每条游走闭合。共享点可属于多个实际游走。
    /// @complexity H 为全部半边数，时间与工作空间 O(H)。
    pub(in crate::algebraic::general) fn extract<const N:usize>(
        arrangement: &Arrangement<'_>, coverage: &Coverage<'_,N>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let n = arrangement.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
        let mut partner = filled(ledger,n,usize::MAX,cancel)?;
        for v in 0..arrangement.vertices.len() {
            observe(cancel)?;
            let ring = coverage.rotation.ring(v);
            let mut previous = ring.iter().rev().copied().find(|&h| coverage.selects(h));
            for &half in ring {
                observe(cancel)?;
                if coverage.selects(half^1) {
                    partner.as_mut_slice()[half^1] = previous.ok_or_else(rejected)?;
                }
                if coverage.selects(half) { previous = Some(half); }
            }
        }
        let mut seen = filled(ledger,n,0u8,cancel)?;
        let mut edges = Buffer::new(ledger,0)?;
        let mut walk_count = 0;
        for start in 0..n {
            observe(cancel)?;
            if seen.as_slice()[start] != 0 || !coverage.selects(start) { continue; }
            let offset = edges.len();
            let mut half = start;
            loop {
                observe(cancel)?;
                require(half<n && coverage.selects(half) && seen.as_slice()[half]==0)?;
                seen.as_mut_slice()[half] = 1;
                let next = partner.as_slice()[half];
                let successor = if next==start { offset } else { edges.len()+1 };
                edges.push(BoundaryEdge { half,successor,walk: walk_count },cancel)?;
                half = next;
                if half==start { break; }
            }
            walk_count += 1;
        }
        Ok(Self { edges,walk_count })
    }
}
