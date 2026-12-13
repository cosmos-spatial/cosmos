//! 两个阈值根的精确实值比较。整数叶子随值复制，局部根基不离开本次比较。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{IntegerSign, RadicalExpression, RadicalWorkspace, RationalRef, field_integer};

// 交叉乘后的带根权绝对和 < 2^131。至多四次异号平方使系数至多 2096 位。
// 有理乘加预检需要 f+g+2 位，须按操作数而非相消后的位数预留。
// 常数差、两权重和两根内式占五行，双外根判号再用至多 4+9+4 行。
const WIDTH: usize = 144;
const ROWS: usize = 24;

/// u + v√r。仅对 v 非零的项要求 r 严格为正。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Square {
    pub u: i128,
    pub v: i128,
    pub r: i128,
}

impl Square {
    pub const fn integer(u: i128) -> Self { Self { u, v: 0, r: 0 } }
}

/// (n + branch·√square) / d。编码相同推出同值，反向判定须调用实值比较。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub n: i128,
    pub d: i128,
    pub branch: i8,
    pub square: Square,
}

impl Parameter {
    pub const fn ratio(n: i128, d: i128) -> Self {
        Self { n, d, branch: 0, square: Square::integer(0) }
    }
}

/// 只借调用方已计量的缓冲。每步重建工作区，不保留之前计算的行号。
pub struct Exact<'a, 'c> {
    words: &'a mut [u32],
    cancel: CancellationToken<'c>,
}

impl<'a, 'c> Exact<'a, 'c> {
    /// 至多两个正底根。行表、乘加和判号暂存共享本次独占工作区。
    pub fn words() -> Result<usize> { RadicalWorkspace::words(ROWS, 2, WIDTH) }

    pub fn new(words: &'a mut [u32], cancel: CancellationToken<'c>) -> Self {
        Self { words, cancel }
    }

    /// 判别式可以为负，仅在非负时产生实根。
    pub fn sign(&mut self, x: Square) -> Result<Ordering> {
        if x.v == 0 { return Ok(x.u.cmp(&0)); }
        let cancel = self.cancel;
        self.evaluate(x, Square::integer(0), |work, [mask, _]| {
            let value = row(work, x, mask, cancel)?;
            work.sign(value)
        })
    }

    /// @brief 比较两组由当前输入域导出的阈值根或有理参数。
    /// @pre d>0，二次根内式已证非负，分支为 −1、0、1。各自偏移和分母绝对值 ≤ 8×10¹⁸。
    /// @post 保留相依根及重根的精确零。容量或取消错误原样退出。
    /// @complexity 固定输入域内 O(1)，最多两底根、两外根，独占缓冲，无动态分配。
    pub fn compare(&mut self, x: Parameter, y: Parameter) -> Result<Ordering> {
        if x.d <= 0 || y.d <= 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
        if x == y { return Ok(Ordering::Equal); }
        // 正分母交叉乘避免形式共轭除法。先受检，避免错误的内部证据触发溢出。
        let c = x.n.checked_mul(y.d)
            .and_then(|a| a.checked_sub(y.n.checked_mul(x.d)?)).ok_or_else(capacity)?;
        if x.branch == 0 && y.branch == 0 { return Ok(c.cmp(&0)); }
        let b = i128::from(x.branch).checked_mul(y.d).ok_or_else(capacity)?;
        let e = (-i128::from(y.branch)).checked_mul(x.d).ok_or_else(capacity)?;
        let cancel = self.cancel;
        self.evaluate(x.square, y.square, |work, [i, j]| {
            let first = RadicalExpression {
                constant: row(work, Square::integer(c), 0, cancel)?,
                weight: row(work, Square::integer(b), 0, cancel)?,
                radicand: row(work, x.square, i, cancel)?,
            };
            let weight = row(work, Square::integer(e), 0, cancel)?;
            let last = row(work, y.square, j, cancel)?;
            work.sign_two_roots(first, weight, last)
        })
    }

    fn evaluate(
        &mut self, a: Square, b: Square,
        run: impl FnOnce(&mut RadicalWorkspace<'_, '_, '_>, [usize; 2]) -> Result<Ordering>,
    ) -> Result<Ordering> {
        self.evaluate_with(a, b, ROWS, WIDTH, run)
    }

    fn evaluate_with(
        &mut self, a: Square, b: Square, rows: usize, width: usize,
        run: impl FnOnce(&mut RadicalWorkspace<'_, '_, '_>, [usize; 2]) -> Result<Ordering>,
    ) -> Result<Ordering> {
        // 相同的底根共用一列。不同但相关的底根由数值层实值判号处理。
        let mut roots = [1; 2];
        let mut count = 0;
        let mut masks = [0; 2];
        for (i, x) in [a, b].into_iter().enumerate() {
            if x.v == 0 { continue; }
            if x.r <= 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
            if count == 0 || roots[0] != x.r {
                roots[count] = x.r;
                count += 1;
            }
            masks[i] = if x.r == roots[0] { 1 } else { 2 };
        }
        let leaves = roots.map(Leaf::new);
        let refs = [&leaves[0].value(self.cancel)?, &leaves[1].value(self.cancel)?];
        let mut work = RadicalWorkspace::new(self.words, rows, &refs[..count], width, self.cancel)?;
        run(&mut work, masks)
    }
}

// 中点差有 11 个输入与中间行，判号再用至多 17 行。带根权绝对和 < 2^224，
// 四次消元后至多 3584 位，预检 7170 位。单独计量，不扩大普通参数比较。
const OBJECTIVE_ROWS: usize = 32;
const OBJECTIVE_WIDTH: usize = 256;

impl Exact<'_, '_> {
    pub fn objective_words() -> Result<usize> {
        RadicalWorkspace::words(OBJECTIVE_ROWS, 2, OBJECTIVE_WIDTH)
    }

    /// @brief 判 l+h−2n/q 的实值符号，用于投影两侧的距离比较。
    /// @pre l、h 满足 compare 的实根合同，0≤n≤q，q 为非静止直段的长度平方。
    /// @post 正值表示左端较近。相依底根或相同位置保留精确零，错误原样退出。
    /// @complexity 固定行表，由本次独占工作区供给，时间与空间均有常数界。
    pub fn midpoint(&mut self, l: Parameter, h: Parameter, n: i128, q: i128) -> Result<Ordering> {
        if l.d <= 0 || h.d <= 0 || q <= 0 || n < 0 || n > q {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        // 不在定宽整数内完成三个分母的乘积。即使 n/q 为简单有理数也不要求先约分。
        let a = l.n.checked_mul(h.d).and_then(|s| s.checked_add(h.n.checked_mul(l.d)?))
            .ok_or_else(capacity)?;
        let b = n.checked_mul(2).ok_or_else(capacity)?;
        let c = l.d.checked_mul(h.d).ok_or_else(capacity)?;
        let weight = |s: i8,d: i128| i128::from(s).checked_mul(d)
            .and_then(|v| v.checked_mul(q)).ok_or_else(capacity);
        let (e,f) = (weight(l.branch,h.d)?,weight(h.branch,l.d)?);
        let cancel = self.cancel;
        self.evaluate_with(l.square,h.square,OBJECTIVE_ROWS,OBJECTIVE_WIDTH,|w,[i,j]| {
            let a = row(w,Square::integer(a),0,cancel)?;
            let q = row(w,Square::integer(q),0,cancel)?;
            let b = row(w,Square::integer(b),0,cancel)?;
            let c = row(w,Square::integer(c),0,cancel)?;
            let (left,right) = (w.mul(a,q)?,w.mul(b,c)?);
            let first = RadicalExpression {
                constant: w.sub(left,right)?,
                weight: row(w,Square::integer(e),0,cancel)?,
                radicand: row(w,l.square,i,cancel)?,
            };
            let weight = row(w,Square::integer(f),0,cancel)?;
            let last = row(w,h.square,j,cancel)?;
            w.sign_two_roots(first,weight,last)
        })
    }
}

pub(crate) fn row(
    work: &mut RadicalWorkspace<'_, '_, '_>, x: Square, mask: usize, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let a = Leaf::new(x.u);
    let a = a.value(cancel)?;
    if x.v == 0 { return work.row(&[(0, &a)]); }
    let b = Leaf::new(x.v);
    work.row(&[(0, &a), (mask, &b.value(cancel)?)])
}

pub(crate) struct Leaf {
    sign: IntegerSign,
    limbs: [u32; 4],
}

impl Leaf {
    pub(crate) fn new(value: i128) -> Self {
        let sign = match value.cmp(&0) {
            Ordering::Less => IntegerSign::Negative,
            Ordering::Equal => IntegerSign::Zero,
            Ordering::Greater => IntegerSign::Positive,
        };
        let limbs = core::array::from_fn(|i| (value.unsigned_abs() >> (32 * i)) as u32);
        Self { sign, limbs }
    }

    pub(crate) fn value(&self, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, 'static>> {
        let n = self.limbs.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1);
        field_integer(self.sign, &self.limbs[..n], cancel)
    }
}

fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
