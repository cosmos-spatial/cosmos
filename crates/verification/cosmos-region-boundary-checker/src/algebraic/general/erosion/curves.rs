use super::super::{
    buffer::{Buffer,filled},events::{Arrangement,carrier_order,reverse},generate::Fragments,geometry::Geometry,
    topology::circle_anchors,
};
use crate::error::{cancel_at,capacity_error,observe,require};
use cosmos_foundation::{ErrorStage,Result};
use cosmos_intersection::{ArcDirection,try_sort};
use cosmos_runtime::{BudgetedScratch,ResourceLedger};
use core::cmp::Ordering;

#[derive(Clone,Copy)]
pub(super) struct Run {
    pub(super) first:usize,
    pub(super) last:usize,
}

struct Graph<'a,'l> {
    arrangement:&'a Arrangement<'l>,
    selected:&'a [bool],
    degree:BudgetedScratch<'l,usize>,
    incident:BudgetedScratch<'l,[usize;2]>,
    anchors:BudgetedScratch<'l,bool>,
}

/// @brief 在真正选中的一维闭支撑上退休同载体普通顶点，并保留必要分支及整圆左右锚。
/// @pre A 为完整受检线弧排列。selected 逐开原子表示实际未被面积覆盖的余曲线。
/// @post 规范直线按端点递增、圆弧取 CCW。每条原子恰被一条输出闭曲段覆盖。
/// @complexity E 条原子用 O(E) 扫描与控制，S 枚选中弧的整圆分组用 O(S log(S+1))，
/// M 条输出用 O(M log(M+1)) 精确比较，数值谓词按实际位长计费。
pub(super) fn coalesce<'l>(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,a:&Arrangement<'l>,selected:&[bool],ledger:&'l ResourceLedger,
) -> Result<Buffer<'l,Run>> {
    let cancel=g.eval.cancel;
    let graph=Graph::new(g,f,a,selected,ledger)?;
    let mut output=Buffer::new(ledger,0)?;
    let halves=a.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
    let mut seen=filled(ledger,selected.len(),false,cancel)?;
    for half in 0..halves {
        observe(cancel)?;
        let atom=half/2;
        if selected[atom] && !seen.as_slice()[atom] && graph.anchors.as_slice()[start(a,half)] {
            let run=graph.trace(g,half,seen.as_mut_slice())?;
            output.push(run,cancel)?;
        }
    }
    try_sort(output.as_mut_slice(),|&u,&v| {
        observe(cancel)?;
        let endpoints=|r:Run|[start(a,r.first),start(a,r.last^1)];
        let order=endpoints(u).cmp(&endpoints(v));
        if order!=Ordering::Equal {return Ok(order);}
        let carrier=|r:Run|f.carriers.as_slice()[a.atoms.as_slice()[r.first/2].carrier];
        carrier_order(g,carrier(u),carrier(v))
    })?;
    check_walks(g,f,&graph,output.as_slice(),seen.as_mut_slice()).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    Ok(output)
}

impl<'a,'l> Graph<'a,'l> {
    fn new(
        g:&mut Geometry<'_, '_>,f:&Fragments<'_>,a:&'a Arrangement<'l>,selected:&'a [bool],ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        let cancel=g.eval.cancel;
        let n=a.vertices.len();
        let mut degree=filled(ledger,n,0usize,cancel)?;
        let mut incident=filled(ledger,n,[0usize;2],cancel)?;
        let mut anchors=filled(ledger,n,false,cancel)?;
        let circles=circle_anchors(g,f,a,selected.iter().enumerate().filter_map(|(i,&v)|v.then_some(i)),ledger)?;
        for (i,atom) in a.atoms.as_slice().iter().enumerate() {
            observe(cancel)?;
            if !selected[i] {continue;}
            for (side,v) in atom.ends.into_iter().enumerate() {
                let d=&mut degree.as_mut_slice()[v];
                if *d<2 {incident.as_mut_slice()[v][*d]=2*i+side;}
                *d=d.checked_add(1).ok_or_else(capacity_error)?;
            }
        }
        for (v,&d) in degree.as_slice().iter().enumerate() {
            observe(cancel)?;
            anchors.as_mut_slice()[v]=if d!=2 || circles.as_slice()[v]!=0 {true} else {
                let [a,b]=incident.as_slice()[v].map(|h|f.carriers.as_slice()[a.atoms.as_slice()[h/2].carrier]);
                carrier_order(g,a,b)?!=Ordering::Equal
            };
        }
        Ok(Self {arrangement:a,selected,degree,incident,anchors})
    }

    fn next(&self,half:usize)->Result<usize> {
        let twin=half^1;
        let v=start(self.arrangement,twin);
        require(self.degree.as_slice()[v]==2)?;
        let [a,b]=self.incident.as_slice()[v];
        if a==twin {return Ok(b);}
        require(b==twin)?;
        Ok(a)
    }

    fn trace(&self,g:&Geometry<'_, '_>,start_half:usize,seen:&mut [bool])->Result<Run> {
        let a=self.arrangement;
        let mut half=start_half;
        loop {
            observe(g.eval.cancel)?;
            require(self.selected[half/2] && !seen[half/2])?;
            seen[half/2]=true;
            if self.anchors.as_slice()[start(a,half^1)] {break;}
            half=self.next(half)?;
        }
        let reversed=match direction(a,start_half) {
            None=>start(a,start_half)>start(a,half^1),
            Some(arc)=>matches!(arc,ArcDirection::Clockwise),
        };
        Ok(if reversed {Run {first:half^1,last:start_half^1}}else{Run {first:start_half,last:half}})
    }

}

fn check_walks(g:&mut Geometry<'_, '_>,f:&Fragments<'_>,graph:&Graph<'_, '_>,runs:&[Run],checked:&mut [bool])->Result<()> {
    let a=graph.arrangement;
    for mark in checked.iter_mut() {
        observe(g.eval.cancel)?;
        *mark=false;
    }
    for &run in runs {
        observe(g.eval.cancel)?;
        let first=start(a,run.first);
        let last=start(a,run.last^1);
        require(first!=last && graph.anchors.as_slice()[first] && graph.anchors.as_slice()[last])?;
        let dir=direction(a,run.first);
        require(match dir {None=>first<last,Some(arc)=>matches!(arc,ArcDirection::Counterclockwise)})?;
        let carrier=f.carriers.as_slice()[a.atoms.as_slice()[run.first/2].carrier];
        let mut half=run.first;
        loop {
            observe(g.eval.cancel)?;
            let id=half/2;
            require(graph.selected[id] && !checked[id])?;
            checked[id]=true;
            let current=f.carriers.as_slice()[a.atoms.as_slice()[id].carrier];
            require(carrier_order(g,carrier,current)?==Ordering::Equal
                && direction(a,half).as_ref().map(core::mem::discriminant)==dir.as_ref().map(core::mem::discriminant))?;
            if half==run.last {break;}
            require(!graph.anchors.as_slice()[start(a,half^1)])?;
            half=graph.next(half)?;
        }
    }
    for (actual,expected) in checked.chunks(256).zip(graph.selected.chunks(256)) {
        observe(g.eval.cancel)?;
        require(actual==expected)?;
    }
    Ok(())
}

pub(super) fn start(a:&Arrangement<'_>,half:usize)->usize {a.atoms.as_slice()[half/2].ends[half%2]}

pub(super) fn direction(a:&Arrangement<'_>,half:usize)->Option<ArcDirection> {
    let kind=a.atoms.as_slice()[half/2].arc;
    if half%2==0 {kind}else{kind.map(reverse)}
}
