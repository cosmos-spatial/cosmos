use super::*;
use cosmos_intersection::ArrangementFaces;
use cosmos_memory::{BufferLayout, Building};
use cosmos_runtime::BudgetedBuffer;

mod face_index;

pub(super) use face_index::face_boundary;

pub(super) fn control_bytes() -> u64 {
    size_of::<(
        [BudgetedScratch<'_, usize>; 7], [BudgetedBuffer<'_, u32, Building>; 3],
        [Result<PreparedResult<'_, u32>>; 3], [Refinement<'_>; 4], [WireNetworkHalfEdge; 4],
        [Result<()>; 10], [usize; 30], [CancellationToken<'_>; 7], [&[u32]; 6],
    )>() as u64 + face_index::control_bytes()
}

/// 两个方向的原子边和规范边一一对应。事件编号仅用于本次投影。
struct Refinement<'a> {
    canonical: &'a [usize],
    left: &'a [usize],
}

impl Refinement<'_> {
    fn map(&self, half: usize) -> Result<usize> {
        Ok(2 * self.canonical.get(half / 2).ok_or_else(rejected)? + half % 2)
    }
}

/// @brief 把已核真面映射回输入的规范点和边，冻结实际半边、环序及左面分界目录。
/// @pre faces 是对同一支撑几何作权威投影及独立检查得到的真面。
/// @post 仅输入规范点公开。弧的计算细分只提供同原子上的一致真面。
/// @complexity P 个规范点、H 条原半边、S 条计算子边、F 个真面，O(P+H+S+F) 时间和 O(P+H+F) 槽。
pub(super) fn prepare<'l>(
    execution: &Execution<'l, '_>, support: &PublishedSupport, faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
) -> Result<(PreparedResult<'l, u32>, usize)> {
    let cancel = execution.cancel;
    let skeleton = faces.components();
    let rotation = skeleton.rotation();
    let events = rotation.events();
    let points = support.point_count();
    let edges = support.edge_count();
    require(points == events.point_count() && edges == events.edge_count()
        && edges == events.original_contours().len() && faces.unbounded_face() == 0)?;
    let halves = edges.checked_mul(2).ok_or_else(capacity_error)?;
    let mut seen = execution.slots::<bool>(edges)?;
    let mut canonical = BudgetedScratch::try_allocate(execution.ledger, edges)?;
    let mut left_faces = BudgetedScratch::try_allocate(execution.ledger, halves)?;
    for atom in 0..edges {
        observe(cancel)?;
        let mut claims = events.edge_sources(atom).ok_or_else(rejected)?;
        let (source, direction) = claims.checked_next()?.ok_or_else(rejected)?;
        require(direction == SourceDirection::Forward && claims.checked_next()?.is_none())?;
        let row = events.source(source).ok_or_else(rejected)?;
        let edge = row.contour();
        require(row.fragment_index() == 0 && !*seen.as_slice().get(edge).ok_or_else(rejected)?)?;
        seen.as_mut_slice()[edge] = true;
        require(events.edge(atom).ok_or_else(rejected)?.endpoints() == support.edge(edge).ok_or_else(rejected)?.endpoints)?;
        canonical.push(edge)?;
        let mut subedges = skeleton.subedges(atom).ok_or_else(rejected)?;
        let first = subedges.next().ok_or_else(rejected)?;
        let [left, right] = faces.half_edge_faces(2 * first).ok_or_else(rejected)?;
        require(left < faces.face_count() && right < faces.face_count())?;
        for child in subedges {
            observe(cancel)?;
            require(faces.half_edge_faces(2 * child) == Some([left, right]))?;
        }
        left_faces.push(left)?;
        left_faces.push(right)?;
    }
    drop(seen);
    let map = Refinement { canonical: canonical.as_slice(), left: left_faces.as_slice() };
    let offsets = halves.checked_mul(2).ok_or_else(capacity_error)?;
    let first_outgoing = offsets.checked_add(points).and_then(|end| end.checked_add(1)).ok_or_else(capacity_error)?;
    let outgoing_end = first_outgoing.checked_add(halves).ok_or_else(capacity_error)?;
    let face_rows = faces.face_count().checked_add(1).ok_or_else(capacity_error)?;
    let boundary_count = face_index::count(map.left, cancel)?;
    let len = outgoing_end.checked_add(face_rows)
        .and_then(|count| count.checked_add(boundary_count)).ok_or_else(capacity_error)?;
    let length = u32::try_from(len).map_err(|_| capacity_error())?;
    let mut owner = BudgetedBuffer::try_allocate(execution.ledger, BufferLayout::for_capacity(u64::from(length))?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(len, 0, cancel)?;
        let words = loan.as_mut_slice();
        for half in 0..halves {
            observe(cancel)?;
            let out = map.map(half)?;
            let left_next = rotation.half_edge(half).ok_or_else(rejected)?.left_next;
            words[2 * out] = as_word(map.map(left_next)?)?;
            words[2 * out + 1] = as_word(map.left[half])?;
        }
        let mut end = first_outgoing;
        for point in 0..points {
            observe(cancel)?;
            words[offsets + point] = as_word(end)?;
            for &raw in rotation.outgoing(point).ok_or_else(rejected)? {
                observe(cancel)?;
                *words.get_mut(end).ok_or_else(rejected)? = as_word(map.map(raw)?)?;
                end += 1;
            }
        }
        require(end == outgoing_end)?;
        words[offsets + points] = as_word(outgoing_end)?;
        face_index::write(execution, words, outgoing_end, halves, faces.face_count())?;
    }
    let frozen = owner.freeze(len).map_err(|(error, _)| error)?;
    let words = frozen.as_slice();
    let mut end = first_outgoing;
    for point in 0..points {
        observe(cancel)?;
        require(words[offsets + point] as usize == end)?;
        for &raw in rotation.outgoing(point).ok_or_else(rejected)? {
            observe(cancel)?;
            let half = map.map(raw)?;
            let actual = rotation.half_edge(raw).ok_or_else(rejected)?;
            let edge = support.edge(half / 2).ok_or_else(rejected)?;
            require(edge.endpoints[half % 2] == point && words[end] as usize == half
                && words[2 * half] as usize == map.map(actual.left_next)?
                && words[2 * half + 1] as usize == map.left[raw])?;
            end += 1;
        }
    }
    require(end == outgoing_end && words[offsets + points] as usize == outgoing_end)?;
    face_index::verify(execution, words, outgoing_end, halves, faces.face_count())?;
    let frozen = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok((frozen, faces.face_count()))
}

fn as_word(value: usize) -> Result<u32> {
    u32::try_from(value).map_err(|_| capacity_error())
}
