use super::{Atom, ClipTruth, PreparedContacts};
use crate::{
    SupportPoint, complete_events::slots, encode::Writer, error::{observe, rejected, require},
    support_intersection::verify_copied_point,
};
use crate::support_intersection::isolated::payload::{ContactPayload, freeze};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{EventMerge, FragmentIntersectionPoint, RefinedHalfEdgeView};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

#[derive(Clone, Copy, Default)]
struct Contact {
    wire: bool,
    material: bool,
    covered: bool,
}

impl Contact {
    fn keep(self) -> bool { self.wire && self.material && !self.covered }
}

pub(super) fn control_bytes() -> usize {
    size_of::<(
        [BudgetedScratch<'_, Contact>; 3], [&[Contact]; 3], [ContactPayload<'_>; 2],
        [FragmentIntersectionPoint<'_, '_, '_, '_, '_>; 2], [Option<RefinedHalfEdgeView>; 2],
        [SupportPoint<'_>; 4], [Contact; 4], [Writer<'_, '_>; 2],
        [Result<usize>; 6], [Result<PreparedContacts<'_>>; 3],
        [usize; 20], [&ResourceLedger; 4], [CancellationToken<'_>; 5],
    )>()
}

/// 以完整原子边汇总真实事件点的贴邻。几何细分所加极值均不成为额外孤点。
/// 冻结后再从已检出边星与真实面逐点核对，写出的标记不参与验收。
pub(super) fn prepare<'l>(
    truth: &ClipTruth<'_, '_>, atoms: &[Atom], ledger: &'l ResourceLedger,
) -> Result<PreparedContacts<'l>> {
    let events = truth.events();
    let cancel = truth.cancel;
    let mut contacts = slots::<Contact>(ledger, events.point_count(), cancel)?;
    require(atoms.len() == events.edge_count())?;
    for (index, atom) in atoms.iter().enumerate() {
        observe(cancel)?;
        let edge = events.edge(index).ok_or_else(rejected)?;
        for point in edge.endpoints() {
            let row = contacts.as_mut_slice().get_mut(point).ok_or_else(rejected)?;
            row.wire |= atom.wire;
            row.material |= atom.material;
            row.covered |= atom.wire && atom.material;
        }
    }
    let mut count = 0;
    for point in contacts.as_slice() {
        observe(cancel)?;
        count += usize::from(point.keep());
    }
    let words = encode(events, contacts.as_slice(), Writer::point_rows(count, None, cancel), cancel)?;
    let frozen = freeze(count, words, ledger, cancel, |output| {
        let writer = Writer::point_rows(count, Some(output), cancel);
        require(encode(events, contacts.as_slice(), writer, cancel)? == words)
    })?;
    drop(contacts);
    verify(truth, frozen.payload())?;
    frozen.prepare()
}

fn encode(
    events: &EventMerge<'_, '_, '_, '_, '_>, contacts: &[Contact],
    mut writer: Writer<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut row = 0;
    for (id, contact) in contacts.iter().enumerate() {
        observe(cancel)?;
        if contact.keep() {
            let point = events.point(id).ok_or_else(rejected)?;
            writer.mark(row)?;
            writer.point(SupportPoint::from_intersection(&point))?;
            row += 1;
        }
    }
    writer.finish()
}

fn verify(truth: &ClipTruth<'_, '_>, data: ContactPayload<'_>) -> Result<()> {
    let events = truth.events();
    let skeleton = truth.material.faces().components();
    if data.count == 0 { require(data.words.is_empty())?; }
    let mut index = 0;
    for vertex in 0..events.point_count() {
        observe(truth.cancel)?;
        let (mut any_wire, mut any_inside, mut on_shared_curve) = (false, false, false);
        for half in skeleton.outgoing(vertex).ok_or_else(rejected)? {
            observe(truth.cancel)?;
            let edge = skeleton.half_edge(half).ok_or_else(rejected)?;
            let has_wire = truth.wire_source(edge.atom)?;
            let has_inside = truth.material_sector(half)?;
            any_wire |= has_wire;
            any_inside |= has_inside;
            on_shared_curve |= has_wire && has_inside;
        }
        if any_wire && any_inside && !on_shared_curve {
            let point = events.point(vertex).ok_or_else(rejected)?;
            verify_copied_point(data.point(index)?, SupportPoint::from_intersection(&point), truth.cancel)?;
            index += 1;
        }
    }
    require(index == data.count)
}
