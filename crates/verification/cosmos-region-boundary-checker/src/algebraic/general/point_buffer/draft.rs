use super::{Buffer,number::{Axis,Center,ExactPoint,Ratio,projection,radical_square,radius_square}};
use crate::error::{observe,rejected};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_intersection::{ArcDirection,FragmentInputLimbs};
use cosmos_pointset_checker::{Point,PointSet};
use cosmos_runtime::ResourceLedger;
mod end;
pub(super) use end::End;

#[derive(Clone,Copy)]
pub(super) struct Disk {
    pub(super) carrier:[Ratio;3],
    pub(super) west:ExactPoint,
    pub(super) east:ExactPoint,
}

#[derive(Clone,Copy,Eq,PartialEq)]
pub(super) struct Span {
    pub(super) disk:usize,
    pub(super) ends:[End;2],
}

pub(super) struct Draft<'l> {
    pub(super) disks:Buffer<'l,Disk>,
    pub(super) cuts:Buffer<'l,Option<[ExactPoint;2]>>,
    pub(super) edges:Buffer<'l,Span>,
    pub(super) stops:Buffer<'l,usize>,
    pub(super) collinear:bool,
}

pub(super) fn center(p:Point)->Center {[i64::from(p.x()),i64::from(p.y())]}

/// @brief 同一中心序产生一批圆弧。共线时相邻中垂线之间的圆周即暴露边界。
/// @post 全圆用左右两个锚点，非零交叠连接各上下弧。相切处保持不同内部连通组，
/// 后续严格发布按真扇区和规范点处理相切。
/// @complexity N 个规范点产生至多 2N 个实际源弧及 O(N) 个定长数值行。
pub(super) fn stage<'l>(
    source:&PointSet,n:usize,diameter:u64,ledger:&'l ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<Draft<'l>> {
    let mut d=Draft {disks:Buffer::new(ledger,n)?,cuts:Buffer::new(ledger,0)?,edges:Buffer::new(ledger,0)?,
        stops:Buffer::new(ledger,0)?,collinear:collinear(source,cancel)?};
    let mut last=None;
    for p in source.iter().map(center) {
        observe(cancel)?;
        let [x,y]=p.map(i128::from);
        let diameter_i=i128::from(diameter);
        let y_axis=Axis::rational(y,1)?;
        d.disks.push(Disk {
            carrier:[Ratio::signed(x,1)?,Ratio::signed(y,1)?,Ratio::positive(radius_square(diameter),4)?],
            west:[Axis::rational(2*x-diameter_i,2)?,y_axis],
            east:[Axis::rational(2*x+diameter_i,2)?,y_axis],
        },cancel)?;
        if d.collinear && let Some(q)=last {
            d.cuts.push(cut(q,p,diameter)?,cancel)?;
        }
        last=Some(p);
    }
    let mut first=0;
    while first<n {
        observe(cancel)?;
        let mut last=first;
        while d.cuts.as_slice().get(last).is_some_and(Option::is_some) {
            observe(cancel)?;
            last+=1;
        }
        d.walk(first,last,cancel)?;
        first=last+1;
    }
    Ok(d)
}

fn collinear(source:&PointSet,cancel:CancellationToken<'_>)->Result<bool> {
    let mut points=source.iter().map(center);
    let (Some([x,y]),Some([u,v]))=(points.next(),points.next()) else {return Ok(true);};
    for [a,b] in points {
        observe(cancel)?;
        if i128::from(u-x)*i128::from(b-y)!=i128::from(v-y)*i128::from(a-x) {return Ok(false);}
    }
    Ok(true)
}

fn cut(p:Center,q:Center,diameter:u64)->Result<Option<[ExactPoint;2]>> {
    let (normal,norm)=projection(p,q);
    let d2=radius_square(diameter);
    if norm>=d2 {return Ok(None);}
    let mut endpoints=[[Axis::rational(0,1)?;2];2];
    for axis in 0..2 {
        let mid=p[axis]+q[axis];
        let weight=normal[axis];
        let [lower,upper]=if weight==0 {
            [Axis::rational(i128::from(mid),2)?;2]
        } else {
            let numerator=radical_square(weight,d2-norm)?;
            Axis::cut_pair(mid,weight<0,Ratio::positive(numerator,4*norm)?)?
        };
        endpoints[0][axis]=lower;
        endpoints[1][axis]=upper;
    }
    Ok(Some(endpoints))
}

impl Draft<'_> {
    fn walk(&mut self,first:usize,last:usize,cancel:CancellationToken<'_>)->Result<()> {
        use End::{East,Lower,Upper,West};
        let mut add=|disk,ends|self.edges.push(Span {disk,ends},cancel);
        if first==last {
            add(first,[West,East])?;
            add(first,[East,West])?;
        } else {
            add(first,[Upper(first),Lower(first)])?;
            for i in first+1..last {add(i,[Lower(i-1),Lower(i)])?;}
            add(last,[Lower(last-1),Upper(last-1)])?;
            for i in (first+1..last).rev() {add(i,[Upper(i),Upper(i-1)])?;}
        }
        self.stops.push(self.edges.len(),cancel)?;
        Ok(())
    }

    pub(super) fn view(&self,arc:Span)->Result<FragmentInputLimbs<'_>> {
        let disk=self.disks.as_slice().get(arc.disk).ok_or_else(rejected)?;
        let [a,b]=arc.ends.map(|key|self.anchor(disk,key).map(|point|point.each_ref().map(Axis::view)));
        Ok(FragmentInputLimbs {coefficients:disk.carrier.each_ref().map(Ratio::view),
            endpoints:[a?,b?],arc_direction:Some(ArcDirection::Counterclockwise)})
    }

    pub(super) fn anchor<'a>(&'a self,disk:&'a Disk,key:End)->Result<&'a ExactPoint> {
        let cut=|i|self.cuts.as_slice().get(i).and_then(|entry:&Option<_>|entry.as_ref()).ok_or_else(rejected);
        match key {
            End::West=>Ok(&disk.west),
            End::East=>Ok(&disk.east),
            End::Lower(i)=>Ok(&cut(i)?[0]),
            End::Upper(i)=>Ok(&cut(i)?[1]),
        }
    }
}
