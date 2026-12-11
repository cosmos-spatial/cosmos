use super::{ArcDirection,BlockKind,Carrier,Fragments,Geometry,Ordering,SourceEdge,rejected};
use crate::algebraic::general::numbers::Value;
use cosmos_foundation::Result;

impl Fragments<'_> {
    pub(super) fn arc_blocks(
        &mut self, g: &mut Geometry<'_, '_>, original: usize, edge: SourceEdge,
        direction: ArcDirection, r: Value, expand: bool, source: usize,
    ) -> Result<()> {
        let cancel = g.eval.cancel;
        let (points, count) = g.split_arc(edge.carrier, edge.endpoints, direction)?;
        let first = self.pieces.len();
        let counter = matches!(direction,ArcDirection::Counterclockwise);
        for j in 0..count-1 {
            let i = if counter {j} else {count-2-j};
            let a = points[i];
            let b = points[i+1];
            self.arc(original,if counter {[a,b]} else {[b,a]},direction,source,cancel)?;
        }
        self.block(first,source,BlockKind::Original,cancel)?;
        if expand {self.radial_sectors(g,edge,&points[..count],r,source,first,!counter)?;}
        Ok(())
    }

    /// @brief 生成实际单调弧各自贡献的闭径向扇区。
    /// @pre points 是由同一载圆上的实际 CCW 父弧切出的有序点，链含至少一片。r>0。
    /// @post 每一扇区只引用相应的父片号，源半径不大于 r 时内边退化到真实圆心。
    pub(in crate::algebraic::general) fn radial_sectors(
        &mut self,g:&mut Geometry<'_, '_>,edge:SourceEdge,points:&[super::Point],
        r:Value,source:usize,first:usize,reverse:bool,
    ) -> Result<()> {
        let cancel=g.eval.cancel;
        let ccw=ArcDirection::Counterclockwise;
        let cw=ArcDirection::Clockwise;
        let Carrier::Circle {center,rho,radius}=edge.carrier else {return Err(rejected());};
        let outer=self.carriers.push(g.offset_circle(center,radius,r,true)?,cancel)?;
        let inner=if g.cmp(radius,r)?==Ordering::Greater {
            Some(self.carriers.push(g.offset_circle(center,radius,r,false)?,cancel)?)
        } else {None};
        for i in 0..points.len()-1 {
            let a = points[i];
            let b = points[i+1];
            let begin = self.pieces.len();
            let u = g.radial_shift(center, a, rho, radius, r, true)?;
            let v = g.radial_shift(center, b, rho, radius, r, true)?;
            let start = self.carriers.push(g.radial_line(center, a)?, cancel)?;
            let end = self.carriers.push(g.radial_line(center, b)?, cancel)?;
            let [p,q] = if inner.is_some() {
                let p = g.radial_shift(center, a, rho, radius, r, false)?;
                let q = g.radial_shift(center, b, rho, radius, r, false)?;
                [p,q]
            } else { [center; 2] };
            self.arc(outer, [u,v], ccw, source, cancel)?;
            self.segment(end, [v,q], source, cancel)?;
            if let Some(inner) = inner { self.arc(inner, [q,p], cw, source, cancel)?; }
            self.segment(start, [p,u], source, cancel)?;
            let parent=first+if reverse {points.len()-2-i} else {i};
            self.block(begin,source,BlockKind::Sector(parent),cancel)?;
        }
        Ok(())
    }
}
