//! 绑定实际生成的闭块与原区域，检查几何关系，不重跑块生成。
mod circular;
mod convolution;
mod original;
mod strip;
pub(in crate::algebraic::general) use original::verify as verify_original;
pub(in crate::algebraic::general) use circular::{cap as verify_cap,sector as verify_sector};
pub(in crate::algebraic::general) use strip::verify as verify_strip;

use crate::algebraic::general::{
    boolean::source::bind, buffer::filled, generate::{BlockKind,Fragment,Fragments},
    geometry::{Carrier,Geometry,Point,SourceEdge},numbers::Value,
};
use crate::{PublishedRegion,error::{observe,rejected,require}};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;

pub(in crate::algebraic::general) fn check(
    g:&mut Geometry<'_, '_>,input:&PublishedRegion,radius:u32,fragments:&Fragments<'_>,ledger:&ResourceLedger,
) -> Result<()> {
    let r=g.integer(i64::from(radius))?;
    let pieces=fragments.pieces.as_slice();
    check_carriers(g,fragments)?;
    if fragments.single_chain {
        return convolution::verify(g,input,radius,r,fragments,ledger);
    }
    check_blocks(g,input,radius,r,fragments,pieces,ledger,false)
}

pub(in crate::algebraic::general) fn check_open(
    g:&mut Geometry<'_, '_>,input:&PublishedRegion,radius:u32,fragments:&Fragments<'_>,ledger:&ResourceLedger,
) -> Result<()> {
    require(!fragments.single_chain)?;
    let r=g.integer(i64::from(radius))?;
    check_carriers(g,fragments)?;
    check_blocks(g,input,radius,r,fragments,fragments.pieces.as_slice(),ledger,true)
}

pub(in crate::algebraic::general) fn check_carriers(g:&mut Geometry<'_, '_>,fragments:&Fragments<'_>) -> Result<()> {
    let cancel=g.eval.cancel;
    for &carrier in fragments.carriers.as_slice() {
        observe(cancel)?;
        let [a,b,c]=carrier.coefficients();
        match carrier {
            Carrier::Line(_)=>{
                g.eval.check_base(&g.numbers,[a,b,c],1)?;
                require(g.sign(a)?!=Ordering::Equal || g.sign(b)?!=Ordering::Equal)?;
            }
            Carrier::Circle {radius,..}=>{
                g.eval.check_base(&g.numbers,[a,b,c,radius],1)?;
                // 载圆求交使用半径平方，冻结后的定位锚点使用半径。两条路径必须读取同一个实圆。
                require(g.with_base([radius,c],18,|w,[r,rho]| {
                    let square=w.mul(r,r)?;
                    let difference=w.sub(square,rho)?;
                    Ok(w.sign(r)?==Ordering::Greater && w.sign(difference)?==Ordering::Equal)
                })?)?;
            }
        }
    }
    Ok(())
}

fn check_blocks(
    g:&mut Geometry<'_, '_>,input:&PublishedRegion,radius:u32,r:Value,fragments:&Fragments<'_>,
    pieces:&[Fragment],ledger:&ResourceLedger,open:bool,
) -> Result<()> {
    let cancel=g.eval.cancel;
    let mut covered=filled(ledger,pieces.len(),0u8,cancel)?;
    let mut subdivisions=filled(ledger,if open && radius>0 {pieces.len()} else {0},0u8,cancel)?;
    let mut strips=filled(ledger,input.edge_count(),0u8,cancel)?;
    let mut caps=filled(ledger,input.point_count(),0u8,cancel)?;
    let mut active=None;
    let mut next=0;
    let mut edge=0;
    for block in fragments.blocks.as_slice() {
        observe(cancel)?;
        let [begin,end]=block.range;
        require(begin==next && begin<end)?;
        let block_pieces=pieces.get(begin..end).ok_or_else(rejected)?;
        for piece in block_pieces {
            require(piece.source==block.source)?;
            if open {
                let carrier=fragments.carriers.as_slice().get(piece.carrier).ok_or_else(rejected)?;
                require(matches!(carrier,Carrier::Circle {..})==piece.arc.is_some())?;
            }
            for p in piece.endpoints {g.eval.check_base(&g.numbers,p,2)?;}
        }
        next=end;
        if matches!(block.kind,BlockKind::Original) {
            require(block.source==edge)?;
            let source=if open {
                let first=block_pieces[0];
                let last=block_pieces[block_pieces.len()-1];
                let carrier=fragments.carriers.as_slice()[first.carrier];
                let source=SourceEdge {carrier,arc:first.arc,endpoints:[first.endpoints[0],last.endpoints[1]]};
                bind::legacy(g,input.edge_input(edge,cancel)?,source)?;
                source
            } else {
                SourceEdge::read(input,edge,&mut g.numbers,&mut g.eval)?
            };
            original::verify(g,fragments,block_pieces,source)?;
            if radius>0 {
                if source.arc.is_some() {
                    for count in &mut covered.as_mut_slice()[begin..end] {*count=1;}
                    if open {
                        for count in &mut subdivisions.as_mut_slice()[begin..end-1] {*count=1;}
                    }
                } else {
                    strips.as_mut_slice()[edge]=1;
                }
            }
            active=Some((edge,source));
            edge+=1;
            continue;
        }
        require(radius>0)?;
        let (id,source)=active.ok_or_else(rejected)?;
        require(id==block.source)?;
        verify_closed(g,block_pieces)?;
        match block.kind {
            BlockKind::Strip=>{
                require(strips.as_slice()[id]==1)?;
                strips.as_mut_slice()[id]=2;
                strip::verify(g,block_pieces,source,r)?;
            }
            BlockKind::Sector(parent)=>{
                let state=covered.as_mut_slice().get_mut(parent).ok_or_else(rejected)?;
                require(*state==1 && pieces[parent].source==id)?;
                *state=2;
                circular::sector(g,fragments,block_pieces,pieces[parent],source,r)?;
            }
            BlockKind::Cap(vertex)=>{
                let slot=caps.as_mut_slice().get_mut(vertex).ok_or_else(rejected)?;
                require(*slot==0)?;
                *slot=1;
                let source_indices=input.edge(id).ok_or_else(rejected)?.endpoints;
                let at=source_indices.into_iter().position(|index|index==vertex).ok_or_else(rejected)?;
                circular::cap(g,fragments,block_pieces,source.endpoints[at],r)?;
            }
            BlockKind::ArcSubdivisionCap(parent)=>{
                let state=subdivisions.as_mut_slice().get_mut(parent).ok_or_else(rejected)?;
                require(*state==1 && pieces[parent].source==id)?;
                *state=2;
                circular::cap(g,fragments,block_pieces,pieces[parent].endpoints[1],r)?;
            }
            BlockKind::Original|BlockKind::ParallelSide|BlockKind::VertexJoin=>return Err(rejected()),
        }
    }
    require(edge==input.edge_count() && next==pieces.len())?;
    for chunk in covered.as_slice().chunks(256).chain(strips.as_slice().chunks(256)).chain(subdivisions.as_slice().chunks(256)) {
        observe(cancel)?;
        require(!chunk.contains(&1))?;
    }
    if radius>0 {
        for chunk in caps.as_slice().chunks(256) {
            observe(cancel)?;
            require(chunk.iter().all(|&x|x==1))?;
        }
    }
    Ok(())
}

pub(in crate::algebraic::general) fn verify_closed(g:&mut Geometry<'_, '_>,pieces:&[Fragment])->Result<()> {
    for (piece,next) in pieces.iter().zip(pieces.iter().cycle().skip(1)) {
        require(g.cmp_point(piece.endpoints[1],next.endpoints[0])?==Ordering::Equal)?;
    }
    Ok(())
}

fn cross(
    g:&mut Geometry<'_, '_>,[h,k]:Point,[x,y]:Point,[u,v]:Point,
) -> Result<[Ordering;2]> {
    g.with_base([h,k,x,y,u,v],48,|w,[h,k,x,y,u,v]| {
        let [a,b,c,d]=[w.sub(x,h)?,w.sub(y,k)?,w.sub(u,h)?,w.sub(v,k)?];
        let ad=w.mul(a,d)?;
        let bc=w.mul(b,c)?;
        let ac=w.mul(a,c)?;
        let bd=w.mul(b,d)?;
        let cross=w.sub(ad,bc)?;
        let dot=w.add(ac,bd)?;
        Ok([w.sign(cross)?,w.sign(dot)?])
    })
}
