use super::{compact,input::Input};
use crate::algebraic::general::{
    buffer::Buffer,check::{check_carriers,verify_original},generate::{Block,BlockKind,Fragment,Fragments},
    geometry::{Carrier,Geometry,SourceEdge},numbers::Value,
};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;
pub(in crate::algebraic::general) mod bind;

pub(super) fn stage<'l>(
    g:&mut Geometry<'l, '_>,inputs:[Input<'_>;2],ledger:&'l ResourceLedger,
) -> Result<(Fragments<'l>,usize)> {
    let cancel=g.eval.cancel;
    let mut f=Fragments {
        carriers:Buffer::new(ledger,0)?,pieces:Buffer::new(ledger,0)?,blocks:Buffer::new(ledger,0)?,
        single_chain:false,
    };
    let left=inputs[0].len();
    let mut number=0;
    let mut split=0;
    for (operand,input) in inputs.into_iter().enumerate() {
        for i in 0..input.len() {
            observe(cancel)?;
            let original=read(g,input,i)?;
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
    require(f.blocks.len()==left.checked_add(inputs[1].len()).ok_or_else(capacity_error)?)?;
    Ok((f,split))
}

/// @brief 从两份实际已发布值复读载体、端点、方向，检查生产片及角色切口。
/// @post 每份输入的真实规范边被同向完整细分，角色只能来自输入的实际有序位置。
pub(super) fn verify(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,split:usize,inputs:[Input<'_>;2],
) -> Result<()> {
    let cancel=g.eval.cancel;
    check_carriers(g,f)?;
    require(!f.single_chain && f.blocks.len()==inputs[0].len().checked_add(inputs[1].len()).ok_or_else(capacity_error)?)?;
    let (mut next,mut number)=(0,0);
    for (operand,input) in inputs.into_iter().enumerate() {
        for i in 0..input.len() {
            observe(cancel)?;
            let block=f.blocks.as_slice().get(number).ok_or_else(rejected)?;
            let [start,end]=block.range;
            require(start==next && start<end && block.source==number && matches!(block.kind,BlockKind::Original))?;
            let pieces=f.pieces.as_slice().get(start..end).ok_or_else(rejected)?;
            let first=pieces.first().ok_or_else(rejected)?;
            let last=pieces.last().ok_or_else(rejected)?;
            let carrier=*f.carriers.as_slice().get(first.carrier).ok_or_else(rejected)?;
            let original=SourceEdge {carrier,endpoints:[first.endpoints[0],last.endpoints[1]],arc:first.arc};
            bind::check(g,input,i,original)?;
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
