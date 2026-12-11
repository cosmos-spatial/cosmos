use crate::algebraic::general::geometry::{Carrier,Geometry,Point};
use crate::error::{rejected,require};
use cosmos_foundation::Result;
use core::cmp::Ordering;

/// 每个真实圆弧至多经过四个内部坐标极点。编号按游走顺序编码，坐标由同载圆重建。
pub(super) fn append(g:&mut Geometry<'_, '_>,code:&mut u32,carrier:Carrier,p:Point) -> Result<()> {
    let Carrier::Circle {center,..}=carrier else {return Ok(());};
    let y=g.cmp(p[1],center[1])?;
    let index=if y==Ordering::Equal {
        match g.cmp(p[0],center[0])? {
            Ordering::Greater=>1,
            Ordering::Less=>3,
            Ordering::Equal=>return Err(rejected()),
        }
    } else {
        if g.cmp(p[0],center[0])?!=Ordering::Equal {return Ok(());}
        if y==Ordering::Greater {2} else {4}
    };
    let mut shift=0;
    while (*code>>shift)&15!=0 {shift+=4;}
    require(shift<16)?;
    *code|=index<<shift;
    Ok(())
}
