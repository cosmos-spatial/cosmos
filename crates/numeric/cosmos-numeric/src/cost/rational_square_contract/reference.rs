//! 独立u128参数/局部/完整返回；下层既有完整家族按实际可见权限作来源。
use crate::{RationalRef,IntegerRef,IntegerSign,NaturalRef,NaturalCapacity,SquareClassification};
use cosmos_foundation::{CancellationToken,Result,error_new_control_cost};
use crate::cost::contract::reference::{s,frame,model as old_model};
type P=(u64,u64,u64);
type CCC=(NaturalCapacity,NaturalCapacity,NaturalCapacity);
type NN<'a,'b>=(NaturalRef<'a>,NaturalRef<'b>);
pub(crate) struct Reference {pub(crate) held:[u128;5],pub(crate) parents:[u128;5],pub(crate) sources:[u128;11],pub(crate) all:u128}
pub(crate) fn model()->Reference {
    let old=old_model();
    let sources=[old.all,error_new_control_cost().unwrap() as u128,old.capacity,old.accessors[2],old.accessors[3],
        old.standard[2],old.observe,old.accessors[0],crate::integer_representation_control_cost().unwrap() as u128,
        crate::cost::rational_normalization_contract::reference::model().all,
        crate::cost::square_root_contract::reference::model().all];
    let bits=|c:&[u128]|frame(&[s::<&RationalRef<'_,'_>>()],
        &[s::<&IntegerRef<'_>>(),2*s::<&NaturalRef<'_>>(),2*s::<Result<P>>(),3*s::<P>(),9*s::<u64>(),3*s::<bool>()],s::<Result<P>>(),true,c);
    let plan=|c:&[u128]|frame(&[s::<&RationalRef<'_,'_>>()],
        &[s::<Result<P>>(),s::<P>(),3*s::<u64>(),3*s::<Result<NaturalCapacity>>(),3*s::<NaturalCapacity>(),s::<CCC>()],s::<Result<CCC>>(),true,c);
    let check=|c:&[u128]|frame(&[s::<&RationalRef<'_,'_>>(),3*s::<&[u32]>(),3*s::<&NaturalCapacity>()],
        &[s::<Result<P>>(),s::<P>(),6*s::<u64>(),6*s::<usize>(),6*s::<bool>()],s::<Result<()>>(),true,c);
    let natural=|c:&[u128]|frame(&[s::<&NaturalRef<'_>>(),3*s::<&mut[u32]>(),3*s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],
        &[3*s::<&mut[u32]>(),s::<Result<NN<'_,'_>>>(),s::<NN<'_,'_>>(),2*s::<NaturalRef<'_>>(),
            s::<&NaturalRef<'_>>(),s::<&[u32]>(),s::<usize>(),s::<bool>(),s::<SquareClassification>()],s::<Result<SquareClassification>>(),true,c);
    let public=|c:&[u128]|frame(&[s::<&RationalRef<'_,'_>>(),3*s::<&mut[u32]>(),3*s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],
        &[2*s::<Result<()>>(),3*s::<&[u32]>(),s::<&IntegerRef<'_>>(),s::<IntegerSign>(),2*s::<&NaturalRef<'_>>(),
            6*s::<&mut[u32]>(),2*s::<Result<SquareClassification>>(),s::<SquareClassification>()],s::<Result<SquareClassification>>(),true,c);
    let qb=bits(&[sources[9],sources[8],sources[10]]);
    let qp=plan(&[qb,sources[2]]);let qc=check(&[qb,sources[3],sources[4],sources[5],sources[1]]);
    let qn=natural(&[sources[10],sources[7],sources[5]]);
    let qpublic=public(&[sources[6],qc,sources[9],sources[8],qn]);
    let all=[sources[0],sources[8],sources[9],sources[10],qp,qpublic].into_iter().max().unwrap();
    Reference {held:[bits(&[]),plan(&[]),check(&[]),natural(&[]),public(&[])],parents:[qb,qp,qc,qn,qpublic],sources,all}
}
