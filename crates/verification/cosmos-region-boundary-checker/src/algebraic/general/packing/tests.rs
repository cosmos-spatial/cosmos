use super::{Packed,STRIDE,prepare,verify};
use crate::algebraic::general::{
    WORKING_SET_LIMIT,buffer::Buffer,controls,events::Arrangement,generate::Fragments,
    geometry::Geometry,topology::{Boundary,Coverage,Runs},
};
use crate::{DirectedFragment,publish_integer_contours};
use cosmos_foundation::{CancellationToken,ErrorCode};
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_numeric::IntegerSign;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;

const CANCEL:CancellationToken<'static>=CancellationToken::empty();

#[test]
fn frozen_witness_rejects_wrong_root_branch_and_wrong_successor() {
    let disk=|c:i32| {
        let [a,b]=[[c-2,0],[c+2,0]];
        [[a,b],[b,a]].map(|[start,end]|DirectedFragment::Arc {
            start,end,center:[c,0],direction:Counterclockwise,
        })
    };
    let source=publish_integer_contours(&[&disk(0),&disk(5)],None,CANCEL,0).unwrap();
    let ledger=ResourceLedger::new(source.borrowed_bytes().unwrap(),controls().unwrap(),
        WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let fragments=Fragments::generate(&source,1,&mut g,&ledger).unwrap();
    let arrangement=Arrangement::construct(&mut g,&fragments,&ledger).unwrap();
    let coverage=Coverage::build(&mut g,&fragments,&arrangement,&ledger).unwrap();
    coverage.verify(&mut g,&arrangement,&fragments,&ledger).unwrap();
    let boundary=Boundary::extract(&arrangement,&coverage,&ledger,CANCEL).unwrap();
    let runs=Runs::coalesce(&mut g,&fragments,&arrangement,&coverage,&boundary,&ledger).unwrap();
    let frozen=prepare(&mut g,&fragments,&arrangement,&coverage,&boundary,&runs,&ledger).unwrap();
    let original=frozen.as_slice();
    let mut copy=Buffer::new(&ledger,original.len()).unwrap();
    copy.extend(original,CANCEL).unwrap();
    let words=copy.as_mut_slice();
    let packed=Packed::read(original).unwrap();
    let mut root_sign=None;
    for i in 0..packed.len() {
        let edge=packed.edge(i).unwrap();
        if !matches!(edge.ends[0][1].coefficient(1,0).unwrap().sign,IntegerSign::Zero) {
            let value=packed.records[i*STRIDE+8] as usize;
            let nstart=2+packed.len()*STRIDE;
            let mut offset=nstart+value+2;
            let roots=edge.ends[0][1].root_count();
            for _ in 0..roots+(1<<roots) {
                offset+=3+words[offset+1] as usize+words[offset+2] as usize;
            }
            root_sign=Some(offset);
            break;
        }
    }
    let sign=root_sign.expect("真实圆圆交点应有非零外层根系数");
    assert!(words[sign]==1 || words[sign]==2);
    words[sign]=3-words[sign];
    let mut test=|candidate:&[u32]| verify::check(Packed::read(candidate).unwrap(),&mut g,&fragments,
        &arrangement,&coverage,&boundary,&runs,&ledger).unwrap_err().code;
    assert_eq!(test(words),ErrorCode::CandidateRejected);
    words[sign]=original[sign];
    words[3]=0;
    assert_eq!(test(words),ErrorCode::CandidateRejected);
}

#[test]
fn tangent_disks_reject_crossed_material_sectors_with_rebuilt_walk() {
    let disk=|c:i32| {
        let [a,b]=[[c-2,0],[c+2,0]];
        [[a,b],[b,a]].map(|[start,end]|DirectedFragment::Arc {
            start,end,center:[c,0],direction:Counterclockwise,
        })
    };
    let source=publish_integer_contours(&[&disk(-3),&disk(3)],None,CANCEL,0).unwrap();
    let ledger=ResourceLedger::new(source.borrowed_bytes().unwrap(),controls().unwrap(),
        WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let fragments=Fragments::generate(&source,1,&mut g,&ledger).unwrap();
    crate::algebraic::general::check::blocks(&mut g,&source,1,&fragments,&ledger).unwrap();
    let arrangement=Arrangement::construct(&mut g,&fragments,&ledger).unwrap();
    crate::algebraic::general::check::embedding(&mut g,&fragments,&arrangement,&ledger).unwrap();
    let coverage=Coverage::build(&mut g,&fragments,&arrangement,&ledger).unwrap();
    coverage.verify(&mut g,&arrangement,&fragments,&ledger).unwrap();
    let mut source_boundary=Boundary::extract(&arrangement,&coverage,&ledger,CANCEL).unwrap();
    assert_eq!(source_boundary.walk_count,2);
    let source_runs=Runs::coalesce(&mut g,&fragments,&arrangement,&coverage,&source_boundary,&ledger).unwrap();
    assert!(prepare(&mut g,&fragments,&arrangement,&coverage,&source_boundary,&source_runs,&ledger).is_ok());
    let contact=[g.integer(0).unwrap();2];
    let mut arrivals=[None;2];
    for (i,e) in source_boundary.edges.as_slice().iter().enumerate() {
        let atom=arrangement.atoms.as_slice()[e.half/2];
        let end=arrangement.vertices.as_slice()[atom.ends[1-e.half%2]];
        if g.cmp_point(end,contact).unwrap()==Ordering::Equal {
            assert!(arrivals[e.walk].replace(i).is_none());
        }
    }
    let [a,b]=arrivals.map(|arrival|arrival.expect("两枚切点入边"));
    let original=source_boundary.edges.as_mut_slice();
    (original[a].successor,original[b].successor)=(original[b].successor,original[a].successor);
    let mut crossed=Boundary {edges:Buffer::new(&ledger,original.len()).unwrap(),walk_count:1};
    let mut at=0;
    for i in 0..original.len() {
        let mut edge=original[at];
        at=edge.successor;
        assert_eq!(at==0,i+1==original.len());
        edge.walk=0;
        edge.successor=if at==0 {0} else {i+1};
        crossed.edges.push(edge,CANCEL).unwrap();
    }
    // 真 Producer 归并消费重编后的上游 8 字游走，冻结记录的实际端点及后继相互吻合。
    let runs=Runs::coalesce(&mut g,&fragments,&arrangement,&coverage,&crossed,&ledger).unwrap();
    assert_eq!(runs.count,1);
    let error=prepare(&mut g,&fragments,&arrangement,&coverage,&crossed,&runs,&ledger).err().unwrap();
    assert_eq!(error.code,ErrorCode::CandidateRejected);
}
