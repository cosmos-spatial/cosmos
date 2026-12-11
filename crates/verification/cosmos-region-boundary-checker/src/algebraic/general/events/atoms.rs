use super::{Buffer, Cut, Fragments, Geometry, Point, observe, rejected, try_sort};
use crate::algebraic::general::geometry::Carrier;
use crate::error::capacity_error;
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;

#[derive(Clone, Copy)]
pub(in crate::algebraic::general) struct Atom {
    pub(in crate::algebraic::general) ends: [usize; 2],
    pub(in crate::algebraic::general) carrier: usize,
    pub(in crate::algebraic::general) arc: Option<ArcDirection>,
    pub(in crate::algebraic::general) delta: i64,
}

pub(in crate::algebraic::general) struct Arrangement<'l> {
    pub(in crate::algebraic::general) vertices: Buffer<'l, Point>,
    pub(in crate::algebraic::general) atoms: Buffer<'l, Atom>,
    pub(in crate::algebraic::general) occurrences: Buffer<'l, Occurrence>,
}

/// 原出现与实际原子边的对应。Checker 自行从出现方向核对净绕数。
#[derive(Clone,Copy)]
pub(in crate::algebraic::general) struct Occurrence {
    pub(in crate::algebraic::general) fragment: usize,
    pub(in crate::algebraic::general) atom: usize,
}

pub(super) fn extract<'l>(
    g: &mut Geometry<'l, '_>, fragments: &Fragments<'l>, cuts: &[Cut], ledger: &'l ResourceLedger,
) -> Result<(Buffer<'l,Atom>,Buffer<'l,Occurrence>)> {
    let cancel = g.eval.cancel;
    let mut candidates = Buffer::new(ledger, 0)?;
    let mut offset = 0;
    for (piece, fragment) in fragments.pieces.as_slice().iter().enumerate() {
        let mut previous = None;
        let positive = g.cmp_point(fragment.endpoints[0],fragment.endpoints[1])? == Ordering::Less;
        let arc = if positive { fragment.arc } else { fragment.arc.map(reverse) };
        while let Some(cut) = cuts.get(offset).filter(|cut| cut.piece == piece) {
            observe(cancel)?;
            if let Some(start) = previous {
                if start != cut.vertex {
                    candidates.push((piece,Atom {
                        ends: [start,cut.vertex], carrier: fragment.carrier, arc, delta: if positive { 1 } else { -1 },
                    }), cancel)?;
                }
            }
            previous = Some(cut.vertex);
            offset += 1;
        }
        if previous.is_none() { return Err(rejected()); }
    }
    if offset != cuts.len() { return Err(rejected()); }
    try_sort(candidates.as_mut_slice(), |a,b| atom_order(g,fragments,a.1,b.1))?;
    let mut result: Buffer<'_,Atom> = Buffer::new(ledger, 0)?;
    let mut occurrences = Buffer::new(ledger,candidates.len())?;
    for &(fragment,entry) in candidates.as_slice() {
        observe(cancel)?;
        if let Some(last) = result.as_mut_slice().last_mut()
            && atom_order(g,fragments,*last,entry)? == Ordering::Equal
        {
            last.delta = last.delta.checked_add(entry.delta).ok_or_else(capacity_error)?;
        } else {
            result.push(entry,cancel)?;
        }
        occurrences.push(Occurrence {fragment,atom:result.len()-1},cancel)?;
    }
    try_sort(occurrences.as_mut_slice(), |a,b| {
        observe(cancel)?;
        Ok((a.fragment,a.atom).cmp(&(b.fragment,b.atom)))
    })?;
    Ok((result,occurrences))
}

fn atom_order(g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: Atom, b: Atom) -> Result<Ordering> {
    let order = a.ends.cmp(&b.ends);
    if order != Ordering::Equal || a.carrier == b.carrier { return Ok(order); }
    let first = f.carriers.as_slice()[a.carrier];
    let last = f.carriers.as_slice()[b.carrier];
    carrier_order(g,first,last)
}

pub(in crate::algebraic::general) fn carrier_order(g:&mut Geometry<'_, '_>,first:Carrier,last:Carrier) -> Result<Ordering> {
    match (first,last) {
        (Carrier::Line(u),Carrier::Line(v)) => compare_line(g,u,v),
        (Carrier::Line(_),_) => Ok(Ordering::Less),
        (Carrier::Circle { .. },Carrier::Line(_)) => Ok(Ordering::Greater),
        (Carrier::Circle { .. },Carrier::Circle { .. }) => {
            for (x,y) in first.coefficients().into_iter().zip(last.coefficients()) {
                let order = g.cmp(x,y)?;
                if order != Ordering::Equal { return Ok(order); }
            }
            Ok(Ordering::Equal)
        }
    }
}

fn compare_line(g: &mut Geometry<'_, '_>, u: [super::super::numbers::Value; 3], v: [super::super::numbers::Value; 3]) -> Result<Ordering> {
    let [a,b,c] = u;
    let [d,e,f] = v;
    let ac = g.sign(a)? == Ordering::Equal;
    let dc = g.sign(d)? == Ordering::Equal;
    if ac != dc { return Ok(ac.cmp(&dc)); }
    let input = [a,b,c,d,e,f];
    let [a,b,c,d,e,f] = input;
    g.eval.run(
        [g.numbers.get(a)?,g.numbers.get(b)?,g.numbers.get(c)?,g.numbers.get(d)?,g.numbers.get(e)?,g.numbers.get(f)?],
        42, |w,_,values| {
            let [a,b,c,d,e,f] = values.map(|x| x.numerator.constant);
            let [a,d] = if ac { [b,e] } else { [a,d] };
            let reverse = w.sign(a)? != w.sign(d)?;
            for (x,y) in if ac { [(c,f),(c,f)] } else { [(b,e),(c,f)] } {
                let lhs = w.mul(x,d)?;
                let rhs = w.mul(y,a)?;
                let diff = w.sub(lhs,rhs)?;
                let cmp = w.sign(diff)?;
                if cmp != Ordering::Equal { return Ok(if reverse { cmp.reverse() } else { cmp }); }
            }
            Ok(Ordering::Equal)
        },
    )
}

pub(in crate::algebraic::general) fn reverse(arc: ArcDirection) -> ArcDirection {
    match arc {
        ArcDirection::Clockwise => ArcDirection::Counterclockwise,
        ArcDirection::Counterclockwise => ArcDirection::Clockwise,
    }
}
