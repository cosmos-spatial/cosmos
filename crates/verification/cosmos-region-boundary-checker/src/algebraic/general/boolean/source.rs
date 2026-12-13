use super::{compact,input::Input};
use crate::algebraic::general::{
    buffer::Buffer,check::{check_carriers,verify_original},generate::{Block,BlockKind,Fragment,Fragments},
    geometry::{Carrier,Geometry,SourceEdge},numbers::Value,
};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::PublishedSupport;
use core::cmp::Ordering;
pub(in crate::algebraic::general) mod bind;
pub(super) mod intervals;

pub(super) fn stage<'l>(
    g:&mut Geometry<'l, '_>,inputs:[Input<'_>;2],ledger:&'l ResourceLedger,
) -> Result<(Fragments<'l>,usize)> {
    stage_pair(g,inputs.map(Input::len),ledger,|g,side,i| read(g,inputs[side],i))
}

pub(super) fn stage_wire<'l>(
    g:&mut Geometry<'l, '_>,region:Input<'_>,wire:&PublishedSupport,ledger:&'l ResourceLedger,
) -> Result<(Fragments<'l>,usize)> {
    stage_pair(g,[region.len(),wire.edge_count()],ledger,|g,side,i| {
        if side==0 { return read(g,region,i); }
        let raw=wire.edge_input(i,g.eval.cancel)?;
        SourceEdge::from_raw(raw,&mut g.numbers,&mut g.eval)
    })
}

/// 只负责按原边顺序做单调细分。两组是材料还是支撑由实际来源及独立核对决定。
pub(super) fn stage_pair<'l>(
    g:&mut Geometry<'l, '_>,lengths:[usize;2],ledger:&'l ResourceLedger,
    mut read_edge:impl FnMut(&mut Geometry<'_, '_>,usize,usize)->Result<SourceEdge>,
) -> Result<(Fragments<'l>,usize)> {
    let cancel=g.eval.cancel;
    let mut f=Fragments {
        carriers:Buffer::new(ledger,0)?,pieces:Buffer::new(ledger,0)?,blocks:Buffer::new(ledger,0)?,
        single_chain:false,
    };
    let mut number=0;
    let mut split=0;
    for (operand,length) in lengths.into_iter().enumerate() {
        for i in 0..length {
            observe(cancel)?;
            let original=read_edge(g,operand,i)?;
            let carrier=f.carriers.push(original.carrier,cancel)?;
            let begin=f.pieces.len();
            if let Some(direction)=original.arc {
                let (points,count)=g.split_arc(original.carrier,original.endpoints,direction)?;
                let clockwise=matches!(direction,ArcDirection::Clockwise);
                for j in 0..count-1 {
                    let i=if clockwise {count-2-j}else{j};
                    let endpoints=if clockwise {[points[i+1],points[i]]}else{[points[i],points[i+1]]};
                    f.pieces.push(Fragment {carrier,endpoints,arc:original.arc,source:number},cancel)?;
                }
            } else {
                f.pieces.push(Fragment {carrier,endpoints:original.endpoints,arc:None,source:number},cancel)?;
            }
            f.blocks.push(Block {source:number,range:[begin,f.pieces.len()],kind:BlockKind::Original},cancel)?;
            number=number.checked_add(1).ok_or_else(capacity_error)?;
        }
        if operand==0 {split=f.pieces.len();}
    }
    require(f.blocks.len()==lengths[0].checked_add(lengths[1]).ok_or_else(capacity_error)?)?;
    Ok((f,split))
}

/// @brief 从两份实际已发布值复读载体、端点、方向，检查生产片及角色切口。
/// @post 每份输入的真实规范边被同向完整细分，角色只能来自输入的实际有序位置。
pub(super) fn verify(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,split:usize,inputs:[Input<'_>;2],
) -> Result<()> {
    verify_pair(g,f,split,inputs.map(Input::len),|g,side,i,edge| bind::check(g,inputs[side],i,edge))
}

/// 每个展平的边号均反查实际持有者与其真边号，仍逐块核验全部单调片。
pub(super) fn verify_sequence<'a>(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, count: usize,
    locate: impl Fn(usize) -> Result<(Input<'a>, usize)>,
) -> Result<()> {
    verify_pair(g, f, f.pieces.len(), [count, 0], |g, _, index, original| {
        let (input, local) = locate(index)?;
        bind::check(g, input, local, original)
    })
}

pub(super) fn verify_wire(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,split:usize,region:Input<'_>,wire:&PublishedSupport,
) -> Result<()> {
    verify_pair(g,f,split,[region.len(),wire.edge_count()],|g,side,i,edge| {
        if side==0 { return bind::check(g,region,i,edge); }
        bind::legacy(g,wire.edge_input(i,g.eval.cancel)?,edge)
    })
}

/// 逐块由真实操作数回查原值和切口。原子端点的载体关联由后续嵌入检查补齐。
fn verify_pair(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,split:usize,lengths:[usize;2],
    mut bind_edge:impl FnMut(&mut Geometry<'_, '_>,usize,usize,SourceEdge)->Result<()>,
) -> Result<()> {
    let cancel=g.eval.cancel;
    check_carriers(g,f)?;
    require(!f.single_chain && f.blocks.len()==lengths[0].checked_add(lengths[1]).ok_or_else(capacity_error)?)?;
    let (mut next,mut number)=(0,0);
    for (operand,length) in lengths.into_iter().enumerate() {
        for i in 0..length {
            observe(cancel)?;
            let block=f.blocks.as_slice().get(number).ok_or_else(rejected)?;
            let [start,end]=block.range;
            require(start==next && start<end && block.source==number && matches!(block.kind,BlockKind::Original))?;
            let pieces=f.pieces.as_slice().get(start..end).ok_or_else(rejected)?;
            let first=pieces.first().ok_or_else(rejected)?;
            let last=pieces.last().ok_or_else(rejected)?;
            let carrier=*f.carriers.as_slice().get(first.carrier).ok_or_else(rejected)?;
            let original=SourceEdge {carrier,endpoints:[first.endpoints[0],last.endpoints[1]],arc:first.arc};
            bind_edge(g,operand,i,original)?;
            verify_original(g,f,pieces,original)?;
            for piece in pieces {
                require(piece.source==number)?;
                for p in piece.endpoints {joint(g,p)?;}
            }
            next=end;
            number+=1;
        }
        if operand==0 {require(next==split)?;}
    }
    require(next==f.pieces.len())
}

pub(in crate::algebraic::general) fn read(g:&mut Geometry<'_, '_>,input:Input<'_>,index:usize)->Result<SourceEdge> {
    let cancel=g.eval.cancel;
    match input {
        Input::Legacy(input)=>SourceEdge::read(input,index,&mut g.numbers,&mut g.eval),
        Input::Algebraic(input)=>{
            let Some(packed)=input.general() else {
                return compact::read(g,input.piece(index).ok_or_else(rejected)?);
            };
            let edge=packed?.edge(index)?;
            let [a,b,c,d]=edge.carry;
            let mut import=|value|g.numbers.import(value,cancel);
            let [a,b,c]=[import(a)?,import(b)?,import(c)?];
            let carrier=if edge.arc.is_some() {Carrier::Circle {center:[a,b],rho:c,radius:import(d)?}}
                else {Carrier::Line([a,b,c])};
            let [[x,y],[u,v]]=edge.ends;
            Ok(SourceEdge {carrier,endpoints:[[import(x)?,import(y)?],[import(u)?,import(v)?]],arc:edge.arc})
        }
    }
}

fn joint(g:&mut Geometry<'_, '_>,[x,y]:[Value;2])->Result<()> {
    g.eval.run([g.numbers.get(x)?,g.numbers.get(y)?],24,|w,roots,[x,y]| {
        require(roots.len()<=2)?;
        let difference=w.sub(x.denominator,y.denominator)?;
        require(w.sign(x.denominator)?==Ordering::Greater && w.sign(difference)?==Ordering::Equal)?;
        let d=x.numerator.radicand;
        let difference=w.sub(d,y.numerator.radicand)?;
        require(w.sign(d)?!=Ordering::Less && w.sign(difference)?==Ordering::Equal)
    })
}
