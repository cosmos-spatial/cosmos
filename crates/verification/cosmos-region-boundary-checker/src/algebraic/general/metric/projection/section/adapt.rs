//! 每次接受端仅对应一条真实边，借用在本片回收前结束。
use super::{table::Table, super::{
    adapt,
    super::{AlgebraicDistanceSource::Boundary, Arena, Edge, Feature, Point, Scalar},
}};
use crate::{PublishedRegionRef, error::{observe,rejected}};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_region_boundary::line_section::{self, Mark, Receiver};

struct Adapter<'a,'l> {
    edge: Edge,
    table: &'a mut Table<'l>,
}

impl<'l,'c> Receiver<Arena<'l,'c>> for Adapter<'_,'l> {
    fn on_arc(&self, w: &mut Arena<'l,'c>, p: Point) -> Result<bool> { self.edge.contains(w,p) }
    fn record(&mut self, w: &Arena<'l,'c>, t: Scalar, mark: Mark) -> Result<()> { self.table.add(w,t,mark) }
}

/// 每片对应一次同步调用。只有核过可达性的临时记录跨越回退，活动索引不能作为成品。
pub(super) fn collect<'l>(
    w: &mut Arena<'l,'_>, material: PublishedRegionRef<'_>, inputs: [RationalInputLimbs<'_>;4],
) -> Result<Table<'l>> {
    let mut table = Table::new(w)?;
    let mark = w.mark();
    let frame = adapt::frame(w,inputs)?;
    let base = w.mark();
    let source = Boundary(material);
    for i in 0..source.count()? {
        observe(w.cancel)?;
        let Feature::Curve(edge) = source.read(i,w)? else { return Err(rejected()); };
        line_section::roots(w,frame,adapt::piece(edge),&mut Adapter {edge,table:&mut table})?;
        w.trim(base);
    }
    w.trim(mark);
    Ok(table)
}
