//! 正向闭邻域块由真实旧区域边界生成，源材料保留原来的内左方向。
mod arc_block;
mod convolution;
mod line_block;
mod block_kind;
pub(super) use convolution::simple_p0;
pub(super) use block_kind::BlockKind;

use super::{buffer::Buffer, geometry::{Carrier, Geometry, Point, SourceEdge}, numbers::Value};
use crate::{PublishedRegion, error::{observe, rejected}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) struct Fragment {
    pub(super) carrier: usize,
    pub(super) endpoints: [Point; 2],
    pub(super) arc: Option<ArcDirection>,
    pub(super) source: usize,
}

pub(super) struct Fragments<'l> {
    pub(super) carriers: Buffer<'l, Carrier>,
    pub(super) pieces: Buffer<'l, Fragment>,
    pub(super) blocks: Buffer<'l,Block>,
    pub(super) single_chain:bool,
}

#[derive(Clone,Copy)]
pub(super) struct Block {
    pub(super) source:usize,
    pub(super) range:[usize;2],
    pub(super) kind:BlockKind,
}

impl<'l> Fragments<'l> {
    pub(super) fn empty(ledger:&'l ResourceLedger) -> Result<Self> {
        Ok(Self {carriers:Buffer::new(ledger,0)?,pieces:Buffer::new(ledger,0)?,
            blocks:Buffer::new(ledger,0)?,single_chain:false})
    }

    /// @brief 原材料与所有边界闭邻域化为有向单调线弧片段。
    /// @complexity N 为原边数。每条旧弧有限切分，每个源端点最多一次整圆帽。
    /// O(N) 次精确构造和 O(N) 个片段控制槽，幅值按各实际位宽分配。
    pub(super) fn generate(
        source: &PublishedRegion, radius: u32, geometry: &mut Geometry<'l, '_>, ledger: &'l ResourceLedger,
    ) -> Result<Self> {
        if radius>0 && simple_p0(source,ledger,geometry.eval.cancel)? {
            return Self::convolve(source,radius,geometry,ledger);
        }
        Self::generate_full(source,radius,geometry,ledger)
    }

    pub(super) fn generate_full(
        source:&PublishedRegion,radius:u32,geometry:&mut Geometry<'l, '_>,ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        Self::neighborhood(source,radius,false,geometry,ledger)
    }

    /// 保留原材料边与各简单邻域块；内缩额外封住人工弧切点处的开邻域缝。
    pub(super) fn neighborhood(
        source:&PublishedRegion,radius:u32,open:bool,geometry:&mut Geometry<'l, '_>,ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        let cancel = geometry.eval.cancel;
        let mut output=Self::empty(ledger)?;
        let r = geometry.integer(i64::from(radius))?;
        let rr = i128::from(radius) * i128::from(radius);
        let rr = if radius == 0 { r } else { square_radius(geometry, r, rr)? };
        let mut capped = BudgetedScratch::try_allocate_filled(ledger, source.point_count(), 0u8, cancel)?;
        for edge in 0..source.edge_count() {
            observe(cancel)?;
            let source_edge = SourceEdge::read(source, edge, &mut geometry.numbers, &mut geometry.eval)?;
            let SourceEdge { carrier, endpoints, arc } = source_edge;
            let original = output.carriers.push(carrier, cancel)?;
            match (carrier, arc) {
                (Carrier::Line(abc), None) => {
                    let begin = output.pieces.len();
                    output.segment(original, endpoints, edge, cancel)?;
                    output.block(begin,edge,BlockKind::Original,cancel)?;
                    if radius > 0 {
                        let begin = output.pieces.len();
                        output.line_block(geometry, abc, endpoints, r, edge)?;
                        output.block(begin,edge,BlockKind::Strip,cancel)?;
                    }
                }
                (Carrier::Circle { .. }, Some(arc)) => {
                    let first=output.blocks.len();
                    output.arc_blocks(geometry,original,source_edge,arc,r,radius>0,edge)?;
                    if open && radius>0 {
                        let [begin,end]=output.blocks.as_slice()[first].range;
                        for parent in begin..end-1 {
                            let center=output.pieces.as_slice()[parent].endpoints[1];
                            output.disk_block(geometry,center,[r,rr],edge,BlockKind::ArcSubdivisionCap(parent))?;
                        }
                    }
                }
                _ => return Err(rejected()),
            }
            if radius == 0 { continue; }
            let info = source.edge(edge).ok_or_else(rejected)?;
            for (point, exact) in info.endpoints.into_iter().zip(endpoints) {
                let done = capped.as_mut_slice().get_mut(point).ok_or_else(rejected)?;
                if *done == 0 {
                    output.disk(geometry,exact,[r,rr],edge,point)?;
                    *done = 1;
                }
            }
        }
        Ok(output)
    }

    /// 生成一直严格正向的圆端盘。四象限片供排列使用。
    pub(super) fn disk(
        &mut self,g:&mut Geometry<'_,'_>,center:Point,[radius,rho]:[Value;2],source:usize,point:usize,
    ) -> Result<()> {
        self.disk_block(g,center,[radius,rho],source,BlockKind::Cap(point))
    }

    fn disk_block(
        &mut self,g:&mut Geometry<'_,'_>,center:Point,[radius,rho]:[Value;2],source:usize,kind:BlockKind,
    ) -> Result<()> {
        let cancel=g.eval.cancel;
        let begin=self.pieces.len();
        let circle=self.carriers.push(Carrier::Circle {center,rho,radius},cancel)?;
        let cardinal=g.cardinal(center,radius)?;
        for i in 0..4 {
            self.arc(circle,[cardinal[i],cardinal[(i+1)%4]],ArcDirection::Counterclockwise,source,cancel)?;
        }
        self.block(begin,source,kind,cancel)
    }

    fn segment(&mut self, carrier: usize, endpoints: [Point; 2], source: usize, cancel: CancellationToken<'_>) -> Result<()> {
        self.pieces.push(Fragment { carrier, endpoints, arc: None, source }, cancel)?;
        Ok(())
    }

    fn arc(&mut self, carrier: usize, endpoints: [Point; 2], arc: ArcDirection, source: usize, cancel: CancellationToken<'_>) -> Result<()> {
        self.pieces.push(Fragment { carrier, endpoints, arc: Some(arc), source }, cancel)?;
        Ok(())
    }

    pub(super) fn block(&mut self,begin:usize,source:usize,kind:BlockKind,cancel:CancellationToken<'_>) -> Result<()> {
        self.blocks.push(Block {source,range:[begin,self.pieces.len()],kind},cancel)?;
        Ok(())
    }
}

fn square_radius(
    g: &mut Geometry<'_, '_>, r: super::numbers::Value, rr: i128,
) -> Result<super::numbers::Value> {
    if let Ok(x) = i64::try_from(rr) { return g.integer(x); }
    let [square] = g.eval.construct_base(&mut g.numbers, [r], 10, |w, [r]| Ok([w.mul(r, r)?]))?;
    Ok(square)
}
