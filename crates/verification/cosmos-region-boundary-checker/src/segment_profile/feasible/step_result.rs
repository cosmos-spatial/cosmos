//! 已验的整段等分可行步号。仅保存最大连续范围，结果不借用原图或窗口。

use core::ops::RangeInclusive;
use cosmos_memory::SharedBuffer;
use cosmos_pointset_checker::Point;

pub(super) fn unpack(word: u64) -> [u32; 2] {
    [(word >> 32) as u32, (word & u64::from(u32::MAX)) as u32]
}

/// 参数 k/q 的全部可行编号 k。区间均为闭区间，按原序排列且任意两段之间至少缺一步。
pub struct FeasibleSteps {
    pub(super) path: [Point;2],
    pub(super) q: u32,
    pub(super) count: u64,
    pub(super) words: SharedBuffer<u64>,
}

impl FeasibleSteps {
    /// 原行程的等分数 q。
    pub fn divisions(&self) -> u32 { self.q }
    /// 最大连续步号段数。
    pub fn len(&self) -> usize { self.words.len() }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }
    /// 全部可行编号的个数。两端都计入时上限为 2³²。
    pub fn step_count(&self) -> u64 { self.count }

    /// 按段号 O(1) 读取原步号的闭区间。
    pub fn get(&self, i: usize) -> Option<RangeInclusive<u32>> {
        let [a,b] = unpack(*self.words.as_slice().get(i)?);
        Some(a..=b)
    }

    /// 遍历连续段，不逐步展开。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = RangeInclusive<u32>> + '_ {
        self.words.as_slice().iter().map(|&word| {
            let [a,b] = unpack(word);
            a..=b
        })
    }

    pub fn first_step(&self) -> Option<u32> { Some(unpack(*self.words.as_slice().first()?)[0]) }
    pub fn last_step(&self) -> Option<u32> { Some(unpack(*self.words.as_slice().last()?)[1]) }

    /// O(log(K+1)) 判定 k 是否落在 K 个已核验的连续步号段中。域外一律为假。
    pub fn contains(&self, k: u32) -> bool {
        let words = self.words.as_slice();
        let i = words.partition_point(|&word| unpack(word)[1] < k);
        words.get(i).is_some_and(|&word| unpack(word)[0] <= k)
    }
}
