//! 按参数事件的左侧、点上、右侧状态核验冻结结果。只读两份已发布输入和实际冻结字。
use super::{operation::Operation, super::{
    PublishedLineProjection as Projection, result::Output,
    scalar::{Numbers, Value, identical, identical_value},
}};
use crate::error::{observe, rejected, require};
use cosmos_foundation::Result;
use core::cmp::Ordering::{Greater, Less};

#[derive(Clone, Copy)]
struct Event<'a> {
    value: Value<'a>,
    ends: bool,
}

#[derive(Default)]
struct Cursor {
    index: usize,
    inside: bool,
}

impl Cursor {
    fn next<'a>(&self, source: &'a Projection) -> Result<Option<Event<'a>>> {
        if self.index == source.interval_count() {
            require(!self.inside)?;
            return Ok(None);
        }
        let item = source.interval(self.index).ok_or_else(rejected)?;
        let value = if self.inside { item.end } else { item.start };
        Ok(Some(Event { value: value.into(), ends: self.inside || item.is_point }))
    }

    /// 单侧规范区间彼此严格分离，同一参数最多有一条记录发生变化。
    /// 单点同时开始和结束，其左右开间的成员均为假。
    fn consume(&mut self, event: Option<Event<'_>>) -> [bool; 3] {
        let before = self.inside;
        let Some(event) = event else { return [before; 3]; };
        if event.ends { self.index += 1; }
        self.inside = !event.ends;
        [before, true, self.inside]
    }
}

/// 验证冻结投影的真实目录和两个源的完整同帧约束。
pub(super) fn frame(
    inputs: [&Projection; 2], data: &Output<'_>, cancel: cosmos_foundation::CancellationToken<'_>,
) -> Result<()> {
    data.directory().verify()?;
    let frame = data.frame()?;
    for source in inputs {
        let original = source.frame()?;
        for (x, y) in frame.origin.into_iter().chain(frame.direction)
            .zip(original.origin.into_iter().chain(original.direction))
        {
            require(identical(x.into(), y.into(), cancel)?)?;
        }
    }
    Ok(())
}

/// @brief 独立扫描两侧端点，核对实际冻结的每次起止及单点归属。
/// @pre 两侧是本次绑定的已发布规范投影，输入幅值均在比较容量内。输出尚未签发。
/// @post 缺项、多项、错帧、吞并间隙或伪造点均拒绝，不以生产次序作证。
/// @complexity 每个事件至少推进一个端点。O(A+B) 次精确比较，另计真实幅值与记录字数。
pub(super) fn output(
    inputs: [&Projection; 2], op: Operation, data: &Output<'_>, numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let cancel = numbers.cancel;
    frame(inputs, data, cancel)?;
    let mut a = Cursor::default();
    let mut b = Cursor::default();
    let mut index = 0;
    loop {
        observe(cancel)?;
        let left = a.next(inputs[0])?;
        let right = b.next(inputs[1])?;
        let (x, take_a, take_b) = match (left, right) {
            (None, None) => break,
            (Some(p), None) => (p.value, left, None),
            (None, Some(q)) => (q.value, None, right),
            (Some(p), Some(q)) => match numbers.wide_cmp(p.value, q.value)? {
                Less => (p.value, left, None),
                Greater => (q.value, None, right),
                _ => (p.value, left, right),
            },
        };
        let u = a.consume(take_a);
        let v = b.consume(take_b);
        let [before, at, after] = core::array::from_fn(|i| match op {
            Operation::Union => u[i] || v[i],
            Operation::Intersection => u[i] && v[i],
        });
        // 非空开间的有限端点必属于闭集。两个端点之间的成员不变。
        require(at || !(before || after))?;
        if at && !before {
            let row = data.interval(index)?;
            require(row.is_point == !after && identical_value(row.start.into(), x, cancel)?)?;
        }
        if at && !after {
            let row = data.interval(index)?;
            require(identical_value(row.end.into(), x, cancel)?)?;
            index += 1;
        }
    }
    require(index == data.count)
}
