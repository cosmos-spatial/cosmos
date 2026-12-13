//! 离散最小值总能达到。静止时借用原表，移动时至多两个不同步号。

use super::{FeasibleSteps, super::{ClearanceFeet, ClearanceParameter, ClearancePoint}};
use core::ops::RangeInclusive;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::Parameter;

/// 非空直段步号表上到指定点最近的所有步号。区间保持原编号，相邻并列只占一段。
pub struct NearestSteps<'a> {
    steps: &'a FeasibleSteps,
    reference: Point,
    // None 仅表示已验证的静止源。非静止源的唯一最优步号用同一首末编号表示。
    winners: Option<[u32;2]>,
}

impl<'a> NearestSteps<'a> {
    pub(super) fn stationary(steps: &'a FeasibleSteps, reference: Point) -> Self {
        Self { steps, reference, winners:None }
    }

    pub(super) fn moving(steps: &'a FeasibleSteps, reference: Point, winners: [u32;2]) -> Self {
        Self { steps, reference, winners:Some(winners) }
    }

    /// 等分数始终对应原直段。
    pub fn divisions(&self) -> u32 { self.steps.divisions() }

    /// 极大连续步号段数，按整数相邻合并。
    pub fn len(&self) -> usize {
        let Some([a,b]) = self.winners else { return self.steps.len(); };
        if u64::from(b) > u64::from(a)+1 { 2 } else { 1 }
    }

    pub fn is_empty(&self) -> bool { self.len() == 0 }

    /// 所有获胜编号的个数，最多 2³²。
    pub fn step_count(&self) -> u64 {
        match self.winners {
            Some([a,b]) => if a == b { 1 } else { 2 },
            None => self.steps.step_count(),
        }
    }

    /// 结果只在非空时存在，首末编号都必然可取。
    pub fn first_step(&self) -> u32 {
        self.winners.map_or_else(|| self.steps.first_step().expect("步号非空"),|w| w[0])
    }

    pub fn last_step(&self) -> u32 {
        self.winners.map_or_else(|| self.steps.last_step().expect("步号非空"),|w| w[1])
    }

    /// 按原步序 O(1) 返回一段，越界返回 None。
    pub fn get(&self, i: usize) -> Option<RangeInclusive<u32>> {
        let Some([a,b]) = self.winners else { return self.steps.get(i); };
        match (i,self.len()) {
            (0,1) => Some(a..=b),
            (0,2) => Some(a..=a),
            (1,2) => Some(b..=b),
            _ => None,
        }
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item=RangeInclusive<u32>> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("最优步号段已核对"))
    }

    pub fn contains(&self, k: u32) -> bool {
        match self.winners {
            Some([a,b]) => k == a || k == b,
            None => self.steps.contains(k),
        }
    }

    /// @brief 仅为获胜编号取自持的真实位置与参考点。非最优、不可行和域外均为 None。
    /// @pre k 按原行程分母解释。读取时原步号表保持只读。
    /// @post 位置仍是 k/d，无网格量化。返回点对可在步号表释放后使用。
    /// @complexity 静止源对 K 个可行段 O(log(K+1))，移动源 O(1)，均不分配。
    pub fn pair(&self, k: u32) -> Option<ClearanceFeet> {
        if !self.contains(k) { return None; }
        let t = ClearanceParameter(Parameter::ratio(i128::from(k),i128::from(self.steps.q)));
        let source = ClearancePoint::on_segment(self.steps.path,t);
        Some(ClearanceFeet::fixed_point(source,self.reference))
    }
}
