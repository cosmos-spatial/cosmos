//! 由已发布源的实际只读记录反向核对候选，不共用生产导入。
mod formula;

use super::Input;
use crate::algebraic::{AlgebraicBoundaryPiece,AlgebraicCoordinate};
use crate::algebraic::general::{geometry::{Carrier,Geometry,SourceEdge},numbers::Value};
use crate::error::{rejected,require};
use cosmos_foundation::Result;
use cosmos_intersection::FragmentInputLimbs;
use cosmos_numeric::IntegerSign;

/// @brief 把候选源边绑定到指定原边的实际端点、解析载体及弧向。
/// @pre 候选端点来自该源边所产首末片，载体经域及正半径核验。
/// @post 紧凑公式以原分母和带符号系数反验，一般值直接比对所属冻结记录。
/// @complexity 每边有限次精确谓词和线性记录读取，无第二份边或数值区。
pub(super) fn check(g:&mut Geometry<'_, '_>,input:Input<'_>,index:usize,edge:SourceEdge)->Result<()> {
    require(matches!(edge.carrier,Carrier::Circle {..})==edge.arc.is_some())?;
    match input {
        Input::Legacy(source)=>legacy(g,source.edge_input(index,g.eval.cancel)?,edge),
        Input::Algebraic(source)=>{
            let Some(packed)=source.general() else {
                return compact(g,source.piece(index).ok_or_else(rejected)?,edge);
            };
            let raw=packed?.edge(index)?;
            require(direction(edge.arc)==direction(raw.arc))?;
            let cancel=g.eval.cancel;
            for (value,term) in edge.carrier.coefficients().into_iter().zip(raw.carry) {
                g.numbers.get(value)?.exact_record(term,cancel)?;
            }
            if let Carrier::Circle {radius,..}=edge.carrier {
                g.numbers.get(radius)?.exact_record(raw.carry[3],cancel)?;
            }
            for (value,term) in edge.endpoints.into_iter().flatten().zip(raw.ends.into_iter().flatten()) {
                g.numbers.get(value)?.exact_record(term,cancel)?;
            }
            Ok(())
        }
    }
}

/// 从旧域 Region 或 WireSet 的实际源借用字段反验候选。
pub(in crate::algebraic::general) fn legacy(
    g:&mut Geometry<'_, '_>,raw:FragmentInputLimbs<'_>,edge:SourceEdge,
) -> Result<()> {
    require(matches!(edge.carrier,Carrier::Circle {..})==edge.arc.is_some())?;
    require(direction(edge.arc)==direction(raw.arc_direction))?;
    let [a,b,mut c]=raw.coefficients;
    if raw.arc_direction.is_none() {
        // 旧线方程为 ax+by+c=0，本模块为 ax+by=c。
        c.sign=negative(c.sign);
    }
    for (value,term) in edge.carrier.coefficients().into_iter().zip([a,b,c]) {
        formula::legacy(g,value,term,None)?;
    }
    for (point,raw) in edge.endpoints.into_iter().zip(raw.endpoints) {
        for (value,term) in point.into_iter().zip(raw) {
            formula::legacy(g,value,term.center,term.radical)?;
        }
    }
    Ok(())
}

fn compact(g:&mut Geometry<'_, '_>,raw:AlgebraicBoundaryPiece,edge:SourceEdge)->Result<()> {
    let ends=match (raw,edge.carrier) {
        (AlgebraicBoundaryPiece::Segment(line),Carrier::Line(terms))=>{
            require(edge.arc.is_none())?;
            let [a,b]=line.normal();
            check_terms(g,terms,[a,b,line.offset()])?;
            line.endpoints()
        }
        (AlgebraicBoundaryPiece::Arc(arc),Carrier::Circle {center,radius,..})=>{
            require(direction(edge.arc)==direction(Some(arc.direction())))?;
            check_terms(g,center,arc.center().coordinates())?;
            formula::compact(g,radius,arc.radius())?;
            arc.endpoints()
        }
        _=>return Err(rejected()),
    };
    for (point,raw) in edge.endpoints.into_iter().zip(ends) {check_terms(g,point,raw.coordinates())?;}
    Ok(())
}

fn check_terms<const N:usize>(
    g:&mut Geometry<'_, '_>,actual:[Value;N],source:[AlgebraicCoordinate;N],
) -> Result<()> {
    for (value,term) in actual.into_iter().zip(source) {formula::compact(g,value,term)?;}
    Ok(())
}

fn direction(d:Option<cosmos_intersection::ArcDirection>) -> Option<core::mem::Discriminant<cosmos_intersection::ArcDirection>> {
    d.as_ref().map(core::mem::discriminant)
}

fn negative(sign:IntegerSign)->IntegerSign {
    match sign {
        IntegerSign::Negative=>IntegerSign::Positive,
        IntegerSign::Positive=>IntegerSign::Negative,
        IntegerSign::Zero=>IntegerSign::Zero,
    }
}
