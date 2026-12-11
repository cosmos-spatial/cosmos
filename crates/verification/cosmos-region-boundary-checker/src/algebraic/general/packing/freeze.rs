use super::{Packed,STRIDE,anchors,verify};
use crate::algebraic::general::{
    buffer::Buffer, events::{Arrangement,reverse}, generate::Fragments, geometry::{Carrier,Geometry},
    numbers::{Numbers,Value}, topology::{Boundary,Coverage,Runs},
};
use crate::error::{cancel_at,capacity_error,observe};
use cosmos_foundation::{ErrorStage,Result};
use cosmos_intersection::ArcDirection;
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer,PreparedResult,ResourceLedger};

pub(in crate::algebraic::general) fn prepare<'l,const N:usize>(
    g: &mut Geometry<'_, '_>, fragments: &Fragments<'_>, arrangement: &Arrangement<'_>,
    coverage: &Coverage<'_,N>, boundary: &Boundary<'_>, runs:&Runs<'_>,ledger: &'l ResourceLedger,
) -> Result<PreparedResult<'l,u32>> {
    let cancel = g.eval.cancel;
    let m = runs.edges.len();
    let mut records = Buffer::new(ledger,m.checked_mul(STRIDE).ok_or_else(capacity_error)?)?;
    let mut numbers = Numbers::new(ledger)?;
    let mut zero=None;
    for edge in runs.edges.as_slice() {
        observe(cancel)?;
        let first=boundary.edges.as_slice()[edge.first].half;
        let last=boundary.edges.as_slice()[edge.last].half;
        let atom = arrangement.atoms.as_slice()[first/2];
        let tail = arrangement.atoms.as_slice()[last/2];
        let ends = [atom.ends[first%2],tail.ends[1-last%2]].map(|id| arrangement.vertices.as_slice()[id]);
        let mut arc = atom.arc;
        if first%2!=0 {
            arc = arc.map(reverse);
        }
        let carrier = fragments.carriers.as_slice()[atom.carrier];
        let mut calculations=0;
        if arc.is_some() {
            let path=boundary.edges.as_slice();
            let mut part=edge.first;
            while part!=edge.last {
                observe(cancel)?;
                let half=path[part].half;
                let point=arrangement.atoms.as_slice()[half/2].ends[1-half%2];
                anchors::append(g,&mut calculations,carrier,arrangement.vertices.as_slice()[point])?;
                part=path[part].successor;
            }
        }
        let [a,b,c] = carrier.coefficients();
        let radius = match carrier {
            Carrier::Line(_) => match zero {
                Some(value)=>value,
                None=>{
                    let value=numbers.integer(0,cancel)?;
                    zero=Some(value);
                    value
                },
            },
            Carrier::Circle { radius,.. } => numbers.copy(&g.numbers,radius,cancel)?,
        };
        let mut copy = |x:Value| -> Result<u32> { Ok(numbers.copy(&g.numbers,x,cancel)?.position()) };
        let [[x,y],[u,v]] = ends;
        let values = [copy(a)?,copy(b)?,copy(c)?,radius.position(),copy(x)?,copy(y)?,copy(u)?,copy(v)?];
        let direction = match arc { None=>0,Some(ArcDirection::Counterclockwise)=>1,Some(ArcDirection::Clockwise)=>2 };
        records.extend(&[small(edge.walk)?,small(edge.successor)?,direction],cancel)?;
        records.extend(&values,cancel)?;
        records.push(calculations,cancel)?;
    }
    let words = records.len().checked_add(numbers.words().len())
        .and_then(|n| n.checked_add(2)).ok_or_else(capacity_error)?;
    let mut candidate = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(words as u64)?)?;
    let mut loan = candidate.loan();
    loan.append(small(m)?)?;
    loan.append(small(runs.count)?)?;
    for chunk in records.as_slice().chunks(256).chain(numbers.words().chunks(256)) {
        observe(cancel)?;
        for &word in chunk { loan.append(word)?; }
    }
    let frozen = candidate.freeze(words).map_err(|(error,_)| error)?;
    verify::check(Packed::read(frozen.as_slice())?,g,fragments,arrangement,coverage,boundary,runs,ledger)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    frozen.try_prepare_shared().map_err(|(error,_)| error)
}

fn small(n:usize) -> Result<u32> { u32::try_from(n).map_err(|_| capacity_error()) }
