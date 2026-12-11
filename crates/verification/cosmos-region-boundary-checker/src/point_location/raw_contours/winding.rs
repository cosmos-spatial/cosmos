use super::RegionPointLocation::{self, Boundary, Exterior, Interior};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{FillRule, try_sort};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::{cmp::Ordering, mem::size_of};

#[derive(Clone, Copy)]
struct Ray {
    direction: [i64; 2],
    delta: i8,
}

pub(super) struct Rays<'a> {
    ledger: &'a ResourceLedger,
    capacity: usize,
    storage: Option<BudgetedScratch<'a, Ray>>,
    used: usize,
}

pub(super) fn control_bytes() -> u64 {
    size_of::<([Rays<'_>; 2], [BudgetedScratch<'_, Ray>; 3], [Ray; 10], [i128; 24], [i64; 32], [usize; 24])>() as u64
}

/// @brief 计算源边对微扰基准扇区的绕数贡献，并记录真实入射射线。
/// @pre 端点和查询是 P0 整纳米点，源边非零。
/// @note q+(ε,ε²) 的高度交叉仍用 [low_y, high_y)。
/// 朝右谓词的首项是 cross(end-start, q-start)，次项 −dy×ε。
/// 非水平边首项为零时，交点在微扰点左侧。两个差分分量绝对值至多 2×10⁹，
/// 先升位相减，用 i128 计算行列式。沿出边逆时针跨越加一，沿入边减一。
pub(super) fn accumulate(
    start: [i32; 2], end: [i32; 2], q: [i32; 2], rays: &mut Rays<'_>,
) -> Result<i128> {
    let [a, b] = [displacement(q, start), displacement(q, end)];
    let side = cross(a, b);
    if side == 0 && between(a[0], b[0]) && between(a[1], b[1]) {
        if a != [0, 0] { rays.push(Ray { direction: a, delta: -1 })?; }
        if b != [0, 0] { rays.push(Ray { direction: b, delta: 1 })?; }
    }
    Ok(if a[1] <= 0 && b[1] > 0 && side > 0 { 1 }
        else if b[1] <= 0 && a[1] > 0 && side < 0 { -1 }
        else { 0 })
}

fn between(a: i64, b: i64) -> bool { a.min(b) <= 0 && a.max(b) >= 0 }

fn displacement(a: [i32; 2], b: [i32; 2]) -> [i64; 2] {
    core::array::from_fn(|i| i64::from(b[i]) - i64::from(a[i]))
}

fn cross([x, y]: [i64; 2], [u, v]: [i64; 2]) -> i128 {
    i128::from(x) * i128::from(v) - i128::from(y) * i128::from(u)
}

fn angle(a: [i64; 2], b: [i64; 2]) -> Ordering {
    // 正 x 射线在扫描末尾，基准微扰位于它的逆时针一侧。
    let second = |[x, y]: [i64; 2]| y < 0 || (y == 0 && x > 0);
    second(a).cmp(&second(b)).then_with(|| 0.cmp(&cross(a, b)))
}

impl<'a> Rays<'a> {
    pub(super) fn new(ledger: &'a ResourceLedger, count: usize) -> Result<Self> {
        let capacity = count.checked_mul(2).ok_or_else(capacity_error)?;
        Ok(Self { ledger, capacity, storage: None, used: 0 })
    }

    pub(super) fn reset(&mut self) { self.used = 0; }

    fn push(&mut self, ray: Ray) -> Result<()> {
        // 任一查询至多得到每条原边的两个端方向。首次真命中才申请定容暂存，
        // 后继查询只复用已初始化前缀，过期方向不参与排序。
        let storage = match &mut self.storage {
            Some(storage) => storage,
            None => self.storage.insert(BudgetedScratch::try_allocate(self.ledger, self.capacity)?),
        };
        if let Some(slot) = storage.as_mut_slice().get_mut(self.used) { *slot = ray; }
        else { storage.push(ray)?; }
        self.used += 1;
        Ok(())
    }

    /// @brief 穿越成组同向射线，按开扇区的材料位判断正则闭包三态。
    /// @pre turns 为微扰基准的真实绕数，入射射线无零向量且来自全部闭走。
    /// @complexity 当前查询有 F 条入射射线，最坏时间 O(F log(F+1))，原地排序。
    pub(super) fn location(
        &mut self, mut turns: i128, rule: FillRule, cancel: CancellationToken<'_>,
    ) -> Result<RegionPointLocation> {
        let selected = |w: i128| match rule { FillRule::EvenOdd => w % 2 != 0, FillRule::NonZero => w != 0 };
        let initial = selected(turns);
        if let Some(storage) = &mut self.storage {
            let rays = &mut storage.as_mut_slice()[..self.used];
            try_sort(rays, |a, b| { observe(cancel)?; Ok(angle(a.direction, b.direction)) })?;
            let mut i = 0;
            while i < rays.len() {
                let ray = rays[i];
                loop {
                    observe(cancel)?;
                    turns += i128::from(rays[i].delta);
                    i += 1;
                    if i == rays.len() || angle(ray.direction, rays[i].direction) != Ordering::Equal { break; }
                }
                // 同向线束中没有开扇区，净增量完成后才观察材料位。
                if selected(turns) != initial { return Ok(Boundary); }
            }
        }
        Ok(if initial { Interior } else { Exterior })
    }
}
