use super::Boundary;
use crate::algebraic::general::{
    buffer::{Buffer,filled},events::{Arrangement,carrier_order},generate::Fragments,geometry::{Carrier,Geometry},
};
use crate::error::{observe,rejected,require};
use cosmos_foundation::Result;
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch,ResourceLedger};
use core::cmp::Ordering;

/// @brief 识别结果边界真实覆盖的整圆，为每个整圆只加入左右极值。
/// @note 单个封闭载圆分组无重合开边，且每个端点恰有两枚入射才覆盖整个圆周。
/// 与其它载体接触或游走在必要点切换时，按载体分组仍可恢复真实整圆。
/// @complexity H 为边界原子数，O(Hlog(H+1)) 次比较，O(H) 控制存储。
pub(in crate::algebraic::general) fn full_circle_anchors<'l>(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,a:&Arrangement<'_>,boundary:&Boundary<'_>,
    ledger:&'l ResourceLedger,
) -> Result<BudgetedScratch<'l,u8>> {
    circle_anchors(g,f,a,boundary.edges.as_slice().iter().map(|edge|edge.half/2),ledger)
}

/// 按实际余曲段或面积边界的选中原子识别整圆，与跨载体接触处的连接无关。
pub(in crate::algebraic::general) fn circle_anchors<'l>(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,a:&Arrangement<'_>,selected:impl Iterator<Item=usize>,
    ledger:&'l ResourceLedger,
) -> Result<BudgetedScratch<'l,u8>> {
    let cancel=g.eval.cancel;
    let vertices=a.vertices.as_slice();
    let atoms=a.atoms.as_slice();
    let carriers=f.carriers.as_slice();
    let mut arcs=Buffer::new(ledger,0)?;
    for id in selected {
        observe(cancel)?;
        if atoms[id].arc.is_some() {arcs.push(id,cancel)?;}
    }
    let compare=|g:&mut Geometry<'_, '_>,first:usize,last:usize| {
        let first=atoms[first].carrier;
        let last=atoms[last].carrier;
        if first==last {Ok(Ordering::Equal)} else {carrier_order(g,carriers[first],carriers[last])}
    };
    try_sort(arcs.as_mut_slice(),|&a,&b|compare(g,a,b))?;
    let mut stamps=filled(ledger,vertices.len(),(usize::MAX,0u8),cancel)?;
    let mut anchors=filled(ledger,vertices.len(),0u8,cancel)?;
    let arcs=arcs.as_slice();
    let mut lo=0;
    while lo<arcs.len() {
        observe(cancel)?;
        let mut hi=lo+1;
        while hi<arcs.len() && compare(g,arcs[lo],arcs[hi])?==Ordering::Equal {
            observe(cancel)?;
            hi+=1;
        }
        let entries=&arcs[lo..hi];
        for &id in entries {
            observe(cancel)?;
            for v in atoms[id].ends {
                let (stamp,count)=&mut stamps.as_mut_slice()[v];
                if *stamp!=lo {(*stamp,*count)=(lo,0);}
                *count=count.checked_add(1).ok_or_else(rejected)?;
                require(*count<=2)?;
            }
        }
        let mut full=true;
        for &id in entries {
            observe(cancel)?;
            full&=atoms[id].ends.into_iter().all(|v|stamps.as_slice()[v].1==2);
        }
        if full {
            let Carrier::Circle {center,..}=carriers[atoms[arcs[lo]].carrier] else {return Err(rejected());};
            for &id in entries {
                observe(cancel)?;
                for v in atoms[id].ends {
                    if anchors.as_slice()[v]==0 && g.cmp(vertices[v][1],center[1])?==Ordering::Equal {
                        anchors.as_mut_slice()[v]=1;
                    }
                }
            }
        }
        lo=hi;
    }
    Ok(anchors)
}
