use super::{
    draft::{Draft,End,center},number::{Axis,Center,ExactPoint,Ratio,radical_square,radius_square,square},
    super::buffer::filled,
};
use crate::error::{observe,rejected,require};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_pointset_checker::PointSet;
use cosmos_runtime::ResourceLedger;

/// @brief 用实际中心和半径独立验证有理圆、规范锚、相邻交点与每条暴露弧。
/// @post 共线短路径的每个暴露弧恰好一次。通用路径的每个源闭圆恰好一次。
/// @complexity N 个点和至多 2N 个源弧用线性认证和 N 个位标记。
pub(super) fn check(
    source:&PointSet,n:usize,diameter:u64,draft:&Draft<'_>,ledger:&ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<()> {
    require(draft.disks.len()==n && draft.cuts.len()==if draft.collinear {n.saturating_sub(1)}else{0})?;
    if draft.collinear && n>1 {check_axis(source,n,cancel)?;}
    let d2=radius_square(diameter);
    let mut previous=None;
    for (i,(p,disk)) in source.iter().map(center).zip(draft.disks.as_slice()).enumerate() {
        observe(cancel)?;
        for (c,x) in disk.carrier[..2].iter().zip(p) {require(c.matches(x<0,u128::from(x.unsigned_abs()),1)?)?;}
        require(disk.carrier[2].matches(false,d2,4)?)?;
        for (point,sign) in [(&disk.west,-1),(&disk.east,1)] {
            let [x,y]=point;
            rational(*y,i128::from(p[1]),1)?;
            rational(*x,2*i128::from(p[0])+sign*i128::from(diameter),2)?;
        }
        if draft.collinear && let Some(q)=previous {
            verify_cut(q,p,d2,draft.cuts.as_slice()[i-1])?;
        }
        previous=Some(p);
    }
    let mut seen=filled(ledger,n,0u8,cancel)?;
    for arc in draft.edges.as_slice() {
        observe(cancel)?;
        let mark=seen.as_mut_slice().get_mut(arc.disk).ok_or_else(rejected)?;
        let left=arc.disk.checked_sub(1).filter(|&i|active(draft,i));
        let right=active(draft,arc.disk).then_some(arc.disk);
        let bit=span(left,right,arc.ends)?;
        require(*mark&bit==0)?;
        *mark|=bit;
    }
    for (i,&mark) in seen.as_slice().iter().enumerate() {
        observe(cancel)?;
        let left=i.checked_sub(1).is_some_and(|j|active(draft,j));
        let right=active(draft,i);
        require(mark==if left!=right {1}else{3})?;
    }
    let mut last=0;
    for &end in draft.stops.as_slice() {
        observe(cancel)?;
        require(last<end && end<=draft.edges.len())?;
        last=end;
    }
    require(last==draft.edges.len())
}

fn check_axis(source:&PointSet,n:usize,cancel:CancellationToken<'_>)->Result<()> {
    let [x,y]=center(source.get(0u64)?);
    let [u,v]=center(source.get((n-1) as u64)?);
    // 用实际首尾定义有向直线，另核排序方向及共线，不沿用生成侧首两点的条件。
    for [a,b] in source.iter().map(center) {
        observe(cancel)?;
        let [dx,dy]=[i128::from(u-x),i128::from(v-y)];
        let [ax,ay]=[i128::from(a-x),i128::from(b-y)];
        require(dx*ay-dy*ax==0)?;
        let along=dx*ax+dy*ay;
        require((0..=dx*dx+dy*dy).contains(&along))?;
    }
    Ok(())
}

fn verify_cut(p:Center,q:Center,diameter2:u128,cut:Option<[ExactPoint;2]>)->Result<()> {
    let [dx,dy]=[q[0]-p[0],q[1]-p[1]];
    let norm=square(dx)+square(dy);
    require(norm>0)?;
    if norm>=diameter2 {return require(cut.is_none());}
    let [below,above]=cut.ok_or_else(rejected)?;
    // 坐标逐项固定在两圆中垂线的对应真分支。恒等式同时绑定两边圆距离为 r。
    for (point,sign) in [(below,-1),(above,1)] {
        for (axis,weight) in [-dy,dx].into_iter().enumerate() {
            let value=point[axis];
            let mid=p[axis]+q[axis];
            if weight==0 {
                rational(value,i128::from(mid),2)?;
            } else {
                let square=radical_square(weight,diameter2-norm)?;
                verify_axis(value,mid,sign*weight<0,[square,4*norm])?;
            }
        }
    }
    Ok(())
}

/// 直接反验与几何中点的符号偏移及其平方。已并入的有理量无需重跑生产开根。
fn verify_axis(value:Axis,mid:i64,negative:bool,[n,d]:[u128;2])->Result<()> {
    if let Some((branch,root))=value.root {
        require(value.center.matches(mid<0,u128::from(mid.unsigned_abs()),2)?)?;
        return require(branch==negative && root.matches(false,n,d)? && root.exact_root().is_none());
    }
    let (minus,num,den)=value.center.parts();
    let signed=i128::try_from(num).map_err(|_|rejected())?;
    let signed=if minus {-signed}else{signed};
    let den_signed=i128::try_from(den).map_err(|_|rejected())?;
    let delta=signed.checked_mul(2)
        .and_then(|n|n.checked_sub(i128::from(mid).checked_mul(den_signed)?)).ok_or_else(rejected)?;
    require(delta!=0 && delta.is_negative()==negative)?;
    let (_,a,b)=Ratio::signed(delta,den.checked_mul(2).ok_or_else(rejected)?)?.parts();
    // 约分后的根分子、分母至多是原 u128 完全平方数的 u64 根。
    let [aa,bb]=[a,b].map(|v|v.checked_mul(v).ok_or_else(rejected));
    require(Ratio::positive(n,d)?.matches(false,aa?,bb?)?)
}

fn rational(value:Axis,n:i128,d:u128)->Result<()> {
    require(value.root.is_none() && value.center.matches(n<0,n.unsigned_abs(),d)?)
}

fn active(draft:&Draft<'_>,i:usize)->bool {
    draft.cuts.as_slice().get(i).is_some_and(Option::is_some)
}

fn span(left:Option<usize>,right:Option<usize>,ends:[End;2])->Result<u8> {
    use End::{East,Lower,Upper,West};
    let bit=match (left,right,ends) {
        (None,None,[West,East])=>1,
        (None,None,[East,West])=>2,
        (None,Some(j),[Upper(a),Lower(b)]) if (a,b)==(j,j)=>1,
        (Some(i),None,[Lower(a),Upper(b)]) if (a,b)==(i,i)=>1,
        (Some(i),Some(j),[Lower(a),Lower(b)]) if (a,b)==(i,j)=>1,
        (Some(i),Some(j),[Upper(a),Upper(b)]) if (a,b)==(j,i)=>2,
        _=>return Err(rejected()),
    };
    Ok(bit)
}
