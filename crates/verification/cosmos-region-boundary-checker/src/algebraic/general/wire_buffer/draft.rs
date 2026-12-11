use super::super::{
    buffer::{Buffer,filled},generate::{BlockKind,Fragment,Fragments},geometry::{Carrier,Geometry,SourceEdge},numbers::Value,
};
use crate::error::{observe,rejected};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::PublishedSupport;

#[derive(Clone,Copy)]
pub(super) struct Parent {
    pub(super) edge:SourceEdge,
    pub(super) range:[usize;2],
}

pub(super) struct Draft<'l> {
    pub(super) blocks:Fragments<'l>,
    pub(super) parents:Buffer<'l,Parent>,
    pub(super) arcs:Buffer<'l,Fragment>,
}

/// @brief 仅把正向闭邻域块送进面积排列，线网本身没有材料贡献。
/// @post 每个规范点号至多一个端盘。扇区的虚拟父片留在独立见证中。
pub(super) fn stage<'l>(
    g:&mut Geometry<'l,'_>,source:&PublishedSupport,radius:[Value;2],ledger:&'l ResourceLedger,
) -> Result<Draft<'l>> {
    let cancel=g.eval.cancel;
    let mut out=Draft {blocks:Fragments::empty(ledger)?,parents:Buffer::new(ledger,source.edge_count())?,
        arcs:Buffer::new(ledger,0)?};
    let mut capped=filled(ledger,source.point_count(),false,cancel)?;
    for i in 0..source.edge_count() {
        observe(cancel)?;
        let raw=source.edge_input(i,cancel)?;
        let edge=SourceEdge::from_raw(raw,&mut g.numbers,&mut g.eval)?;
        let first=out.arcs.len();
        match (edge.carrier,edge.arc) {
            (Carrier::Line(terms),None)=>{
                let begin=out.blocks.pieces.len();
                out.blocks.line_block(g,terms,edge.endpoints,radius[0],i)?;
                out.blocks.block(begin,i,BlockKind::Strip,cancel)?;
            }
            (Carrier::Circle {..},Some(ArcDirection::Counterclockwise))=>{
                let (points,count)=g.split_arc(edge.carrier,edge.endpoints,ArcDirection::Counterclockwise)?;
                let points=&points[..count];
                let carrier=out.blocks.carriers.push(edge.carrier,cancel)?;
                for p in points.windows(2) {
                    out.arcs.push(Fragment {carrier,endpoints:[p[0],p[1]],arc:edge.arc,source:i},cancel)?;
                }
                out.blocks.radial_sectors(g,edge,points,radius[0],i,first,false)?;
            }
            _=>return Err(rejected()),
        }
        out.parents.push(Parent {edge,range:[first,out.arcs.len()]},cancel)?;
        let ids=source.edge(i).ok_or_else(rejected)?.endpoints;
        for (id,point) in ids.into_iter().zip(edge.endpoints) {
            let seen=capped.as_mut_slice().get_mut(id).ok_or_else(rejected)?;
            if !*seen {
                out.blocks.disk(g,point,radius,i,id)?;
                *seen=true;
            }
        }
    }
    Ok(out)
}
