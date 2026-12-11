//! 两份缓冲的受控互斥分区；调用入口先核完整长度。
//! 所有调用点的完整字数均来自已受检容量对象；分区不增加位许可或存储所有权。
//! 顺序 split_at_mut 只移动独占借用，末尾多余字不读写；不分配或保存持久引用。
use cosmos_numeric::{RationalSlot, RationalWorkspace};

pub(crate) fn chunks<'a, const N: usize>(buffer: &'a mut [u32], words: usize) -> [&'a mut [u32]; N] {
    let mut rest = buffer;
    core::array::from_fn(|_| {
        let current = core::mem::take(&mut rest);
        let (head, tail) = current.split_at_mut(words);
        rest = tail;
        head
    })
}

pub(crate) fn slots<'a, const N: usize>(buffer: &'a mut [u32], words: usize) -> [RationalSlot<'a>; N] {
    let mut rest = buffer;
    core::array::from_fn(|_| {
        let current = core::mem::take(&mut rest);
        let (n, tail) = current.split_at_mut(words);
        let (d, tail) = tail.split_at_mut(words);
        rest = tail;
        RationalSlot {
            numerator: n,
            denominator: d,
        }
    })
}

pub(crate) fn work(parts: [&mut [u32]; 8]) -> RationalWorkspace<'_> {
    let [r0, r1, r2, r3, r4, r5, r6, r7] = parts;
    RationalWorkspace {
        r0,
        r1,
        r2,
        r3,
        r4,
        r5,
        r6,
        r7,
    }
}

pub(crate) fn reborrow<'s>(r: &'s mut RationalWorkspace<'_>) -> RationalWorkspace<'s> {
    RationalWorkspace {
        r0: &mut *r.r0,
        r1: &mut *r.r1,
        r2: &mut *r.r2,
        r3: &mut *r.r3,
        r4: &mut *r.r4,
        r5: &mut *r.r5,
        r6: &mut *r.r6,
        r7: &mut *r.r7,
    }
}
