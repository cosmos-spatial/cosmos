use super::{PreparedRegion, encode::Writer, payload::Payload, shape::Shape};
use crate::{
    error::{cancel_at, capacity_error, observe, require},
    region_boolean::CheckedConvexSum,
};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::IntegerSign;
use cosmos_region_boundary::polygon_sum::Vertex;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};
use core::mem::size_of;

mod check;

/// @brief 将同账已核唯一凸子和直接写入常规 Region。冻结记录从真实封闭底稿独立回读。
/// @pre 只有完整凸块对检查能给出该窄域令牌。单一 CCW 游走无孔，无连续同向边。
/// @complexity N 生成边，点和原始直线键排序 O(N log N)，编码和冻结检查 O(N)。
pub(crate) fn prepare<'l>(
    source: &CheckedConvexSum<'_>,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    let ring = source.vertices();
    let shape = Shape::from_counts(ring.len(), ring.len(), 1, 2)?;
    let (owner, words) = {
        let order = Order::new(ring, ledger, cancel)?;
        let words = encode(ring, &order, shape, None, cancel)?;
        let mut owner = BudgetedBuffer::<u32, _>::try_allocate(
            ledger,
            BufferLayout::for_capacity(words as u64)?,
        )?;
        {
            let mut loan = owner.loan();
            loan.fill_to(words, 0, cancel)?;
            let output = loan.as_mut_slice();
            require(encode(ring, &order, shape, Some(output), cancel)? == words)?;
            before_freeze(output);
        }
        (owner, words)
    };
    let frozen = owner.freeze(words).map_err(|(error, _)| error)?;
    check::verify(
        source,
        &Payload {
            shape,
            words: frozen.as_slice(),
        },
        cancel,
    )
    .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    let words = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok(PreparedRegion { words, shape })
}

struct Order<'l> {
    points: BudgetedScratch<'l, u32>,
    point_ids: BudgetedScratch<'l, u32>,
    lines: BudgetedScratch<'l, ([i64; 3], u32)>,
    edge_ids: BudgetedScratch<'l, u32>,
}

impl<'l> Order<'l> {
    fn new(
        ring: &[Vertex],
        ledger: &'l ResourceLedger,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let n = ring.len();
        let mut points = BudgetedScratch::try_allocate(ledger, n)?;
        let mut lines = BudgetedScratch::try_allocate(ledger, n)?;
        for (i, &point) in ring.iter().enumerate() {
            observe(cancel)?;
            let id = u32::try_from(i).map_err(|_| capacity_error())?;
            points.push(id)?;
            lines.push((primitive_line(point, ring[(i + 1) % n])?, id))?;
        }
        cosmos_intersection::try_sort(points.as_mut_slice(), |&a, &b| {
            observe(cancel)?;
            Ok(ring[a as usize].cmp(&ring[b as usize]))
        })?;
        cosmos_intersection::try_sort(lines.as_mut_slice(), |a: &([i64; 3], u32), b| {
            observe(cancel)?;
            Ok(a.cmp(b))
        })?;
        let mut point_ids = BudgetedScratch::try_allocate_filled(ledger, n, 0u32, cancel)?;
        let mut edge_ids = BudgetedScratch::try_allocate_filled(ledger, n, 0u32, cancel)?;
        for (i, (&point, &(_, edge))) in points.as_slice().iter().zip(lines.as_slice()).enumerate()
        {
            observe(cancel)?;
            point_ids.as_mut_slice()[point as usize] = i as u32;
            edge_ids.as_mut_slice()[edge as usize] = i as u32;
        }
        Ok(Self {
            points,
            point_ids,
            lines,
            edge_ids,
        })
    }
}

fn encode(
    ring: &[Vertex],
    order: &Order<'_>,
    shape: Shape,
    output: Option<&mut [u32]>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let n = ring.len();
    let mut out = Writer::new(output, shape.records, cancel);
    for &id in order.points.as_slice() {
        out.begin_record()?;
        for coordinate in ring[id as usize] {
            out.word(0)?;
            integer(&mut out, coordinate)?;
        }
    }
    let point_ids = order.point_ids.as_slice();
    let edge_ids = order.edge_ids.as_slice();
    for &(coefficients, edge) in order.lines.as_slice() {
        out.begin_record()?;
        let i = edge as usize;
        let next = (i + 1) % n;
        for field in [point_ids[i], point_ids[next], 0, edge_ids[next], 1, 0, 0] {
            out.word(field as usize)?;
        }
        for value in coefficients {
            integer(&mut out, value)?;
        }
    }
    let start = order.lines.as_slice()[0].1 as usize;
    out.begin_record()?;
    out.word(1)?;
    out.word(n)?;
    for i in 0..n {
        observe(cancel)?;
        out.word(edge_ids[(start + i) % n] as usize)?;
    }
    out.begin_record()?;
    out.word(0)?;
    out.word(n)?;
    for i in 0..n {
        observe(cancel)?;
        out.word(i)?;
    }
    out.begin_record()?;
    for value in [1, 1, 0] {
        out.word(value)?;
    }
    let (records, words) = out.finish()?;
    require(records == shape.records)?;
    Ok(words)
}

fn primitive_line([x, y]: Vertex, [u, v]: Vertex) -> Result<[i64; 3]> {
    let (a, b) = (y - v, u - x);
    let divisor = gcd(a.unsigned_abs(), b.unsigned_abs()) as i64;
    require(divisor > 0)?;
    let c = i64::try_from(i128::from(x) * i128::from(v) - i128::from(y) * i128::from(u))
        .map_err(|_| capacity_error())?;
    let scale = if (a, b) < (0, 0) { -divisor } else { divisor };
    Ok([a / scale, b / scale, c / scale])
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn integer(out: &mut Writer<'_, '_>, value: i64) -> Result<()> {
    let sign = if value > 0 {
        IntegerSign::Positive
    } else if value < 0 {
        IntegerSign::Negative
    } else {
        IntegerSign::Zero
    };
    let n = value.unsigned_abs();
    let words = [n as u32, (n >> 32) as u32];
    let len = if words[1] != 0 {
        2
    } else {
        usize::from(words[0] != 0)
    };
    out.raw_rational(sign, &words[..len], &[1])
}

pub(crate) fn control_bytes() -> u64 {
    size_of::<(
        [Order<'_>; 4],
        [BudgetedScratch<'_, u32>; 10],
        [Writer<'_, '_>; 4],
        [Shape; 6],
        [Payload<'_>; 4],
        [PreparedRegion<'_>; 3],
        [[i64; 3]; 9],
        [Vertex; 21],
        [i128; 20],
        [usize; 40],
        [CancellationToken<'_>; 9],
    )>() as u64
        + check::control_bytes()
}
