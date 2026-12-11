use super::{
    polar, store::{Key, Store}, support::Support,
    super::{encode::Writer, line_projection::{arena::write_value, scalar::{Numbers, Value}}},
};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, try_sort};
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering::{Equal, Greater};

#[derive(Clone, Copy)]
pub(super) struct Arc { start: Key, end: Key }

/// 只保留当前最小值的原见证。遇严格新最小时原幅值区和编号全量复用。
pub(super) struct Ties<'l> {
    words: Store<'l, u32>,
    points: Store<'l, Key>,
    arcs: Store<'l, Arc>,
    distance: Option<Key>,
    circle: bool,
}

impl<'l> Ties<'l> {
    pub(super) fn new(ledger: &'l ResourceLedger) -> Result<Self> {
        Ok(Self { words: Store::new(ledger)?, points: Store::new(ledger)?, arcs: Store::new(ledger)?,
            distance: None, circle: false })
    }

    pub(super) fn clear(&mut self) {
        self.words.clear();
        self.points.clear();
        self.arcs.clear();
        self.distance = None;
        self.circle = false;
    }

    pub(super) fn squared(&self) -> Result<Option<Value<'_>>> {
        self.distance.map(|key| self.words.read(key).coordinate().map(Into::into)).transpose()
    }

    pub(super) fn offer(&mut self, d2: Value<'_>, support: Support<'_>, numbers: &mut Numbers<'_, '_>) -> Result<()> {
        match self.squared()?.map(|old| numbers.cmp(d2, old)).transpose()? {
            Some(Greater) => return Ok(()),
            Some(Equal) => (),
            _ => {
                self.clear();
                self.set_distance(d2, numbers.cancel)?;
            }
        }
        self.add(support, numbers.cancel)
    }

    pub(super) fn set_distance(&mut self, d2: Value<'_>, cancel: CancellationToken<'_>) -> Result<()> {
        self.distance = Some(self.words.append(cancel, |writer| write_value(writer, d2))?);
        Ok(())
    }

    pub(super) fn add(&mut self, support: Support<'_>, cancel: CancellationToken<'_>) -> Result<()> {
        let mut store = |point| self.words.append(cancel, |writer| write_point(writer, point));
        match support {
            Support::Point(point) => self.points.push(store(point)?, cancel),
            Support::Arc { endpoints: [a, b], direction } => {
                let (start, end) = if matches!(direction, ArcDirection::Counterclockwise) {
                    (store(a)?, store(b)?)
                } else {
                    (store(b)?, store(a)?)
                };
                self.arcs.push(Arc { start, end }, cancel)
            }
        }
    }

    /// @brief 把同一最近圆上的真实闭边合为最大逆时针弧，取互异未覆盖孤点。
    /// @pre 所有见证到 Q 的正平方距离相同，输入圆弧开内部不交，端点分别按真实弧向归一。
    /// @post 角序从正横轴起。若闭覆盖完整，整圆只占一个记录且没有孤点或真子弧。
    /// @complexity T 为等距见证数，O(T log(T+1)) 次精确比较，原地归并，控制 O(1)。
    pub(super) fn normalize(&mut self, query: [Value<'_>; 2], numbers: &mut Numbers<'_, '_>) -> Result<()> {
        let words = &self.words;
        let mut cmp = |a, b| polar::compare(point(words, a)?, point(words, b)?, query, numbers);
        let arcs = self.arcs.as_mut_slice();
        try_sort(arcs, |a, b| cmp(a.start, b.start))?;
        let mut used = 0;
        for i in 0..arcs.len() {
            let next = arcs[i];
            if used > 0 && cmp(arcs[used - 1].end, next.start)? == Equal {
                arcs[used - 1].end = next.end;
            } else {
                arcs[used] = next;
                used += 1;
            }
        }
        if used > 1 && cmp(arcs[0].start, arcs[used - 1].end)? == Equal {
            arcs[used - 1].end = arcs[0].end;
            for i in 1..used {
                observe(numbers.cancel)?;
                arcs[i - 1] = arcs[i];
            }
            used -= 1;
        }
        self.arcs.truncate(used);
        let arcs = self.arcs.as_slice();
        let points = self.points.as_mut_slice();
        if let [Arc { start, end }] = arcs
            && polar::compare(point(words, *start)?, point(words, *end)?, query, numbers)? == Equal
        {
            self.circle = true;
            self.arcs.clear();
            self.points.clear();
            return Ok(());
        }
        try_sort(points, |&a, &b| polar::compare(point(words, a)?, point(words, b)?, query, numbers))?;
        let mut used = 0;
        for i in 0..points.len() {
            let key = points[i];
            let p = point(words, key)?;
            if used > 0 && polar::compare(point(words, points[used - 1])?, p, query, numbers)? == Equal { continue; }
            if covered(arcs, p, words, query, numbers)? { continue; }
            points[used] = key;
            used += 1;
        }
        self.points.truncate(used);
        Ok(())
    }

    pub(super) fn write(&self, output: &mut Store<'_, u32>, query: [i32; 2], cancel: CancellationToken<'_>) -> Result<()> {
        let squared = self.squared()?;
        let points = self.points.as_slice();
        let arcs = self.arcs.as_slice();
        let mut point_words = 0usize;
        for &key in points {
            observe(cancel)?;
            point_words = point_words.checked_add(self.words.read(key).remaining().len()).ok_or_else(capacity_error)?;
        }
        output.append(cancel, |writer| {
            for coordinate in query { writer.word(coordinate as u32 as usize)?; }
            let Some(squared) = squared else { return writer.word(0); };
            writer.word(1)?;
            write_value(writer, squared)?;
            writer.word(points.len())?;
            writer.word(arcs.len() + usize::from(self.circle))?;
            writer.word(point_words)?;
            for &key in points { writer.limbs(self.words.read(key).remaining())?; }
            if self.circle { writer.word(1)?; }
            for &Arc { start, end } in arcs {
                writer.word(0)?;
                writer.limbs(self.words.read(start).remaining())?;
                writer.limbs(self.words.read(end).remaining())?;
            }
            Ok(())
        })?;
        Ok(())
    }

}

fn covered(
    arcs: &[Arc], p: [Value<'_>; 2], words: &Store<'_, u32>, query: [Value<'_>; 2], numbers: &mut Numbers<'_, '_>,
) -> Result<bool> {
    let (mut lo, mut hi) = (0, arcs.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if polar::compare(point(words, arcs[mid].start)?, p, query, numbers)? == Greater { hi = mid; }
        else { lo = mid + 1; }
    }
    let Some(arc) = lo.checked_sub(1).and_then(|i| arcs.get(i)).or_else(|| arcs.last()) else { return Ok(false); };
    polar::contains([point(words, arc.start)?, point(words, arc.end)?], p, query, numbers)
}

fn point<'a>(words: &'a Store<'_, u32>, key: Key) -> Result<[Value<'a>; 2]> {
    Ok(words.read(key).point()?.0.map(Into::into))
}

fn write_point(writer: &mut Writer<'_, '_>, point: [Value<'_>; 2]) -> Result<()> {
    for v in point { write_value(writer, v)?; }
    Ok(())
}

pub(super) fn control() -> u64 {
    core::mem::size_of::<([Store<'_, Key>; 6], [Store<'_, Arc>; 6], [Store<'_, u32>; 6], [Ties<'_>; 4],
        [Key; 36], [Arc; 16], [Value<'_>; 28], [Writer<'_, '_>; 5])>() as u64
}
