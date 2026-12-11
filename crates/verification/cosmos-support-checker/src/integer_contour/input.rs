use super::DirectedFragment;
use cosmos_intersection::ContourClosure;
use core::mem::size_of_val;

/// 使用原遍历顺序与显式开闭声明的整纳米线弧轮廓。
#[derive(Clone, Copy)]
pub struct DirectedContour<'a> {
    pub fragments: &'a [DirectedFragment],
    pub closure: ContourClosure,
}

/// 整纳米适配器的轮廓目录。各消费者只选择符合其对象域的输入方式。
#[derive(Clone, Copy)]
pub enum IntegerContours<'a> {
    Closed(&'a [&'a [DirectedFragment]]),
    Declared(&'a [DirectedContour<'a>]),
}

impl<'a> IntegerContours<'a> {
    pub(super) fn len(self) -> usize {
        match self { Self::Closed(rows) => rows.len(), Self::Declared(rows) => rows.len() }
    }

    pub(super) fn directory(self) -> (*const (), usize) {
        match self {
            Self::Closed(rows) => (rows.as_ptr().cast(), size_of_val(rows)),
            Self::Declared(rows) => (rows.as_ptr().cast(), size_of_val(rows)),
        }
    }

    pub(super) fn iter(self) -> impl DoubleEndedIterator<Item = DirectedContour<'a>> {
        (0..self.len()).map(move |index| match self {
            Self::Closed(rows) => DirectedContour { fragments: rows[index], closure: ContourClosure::Closed },
            Self::Declared(rows) => rows[index],
        })
    }
}
