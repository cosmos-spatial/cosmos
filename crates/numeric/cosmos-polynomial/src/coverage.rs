//! 低次覆盖记录与显式字区规划。

use crate::{Polynomial, Roots, Workspace, dense::short, workspace::table};
use cosmos_foundation::{CancellationToken, Result};

/// 用于独立复核的代数记录。G、Q、K 满足 P=GQ、P′=GK。
/// 若存在素数，meta[0] 为 λ，meta[1] 为 M，lifted 每两槽是一项的低位系数，省略首一项。
/// 一次每项第二槽为零，一次、二次各自按模 p 种子递增。tail 保存整个剩余首一因子。
/// 无素数分支只适用于 Q 次数≤2，lifted 和 tail 为空。
pub struct Coverage<'p, 'a> {
    pub g: &'p Polynomial<'a>,
    pub q: &'p Polynomial<'a>,
    pub k: &'p Polynomial<'a>,
    pub meta: &'p Polynomial<'a>,
    pub lifted: &'p Polynomial<'a>,
    pub tail: &'p Polynomial<'a>,
    pub prime: Option<u32>,
    pub linear: usize,
    pub quadratic: usize,
}

pub(crate) struct Proof<'a> {
    pub(crate) g: Polynomial<'a>,
    pub(crate) q: Polynomial<'a>,
    pub(crate) k: Polynomial<'a>,
    pub(crate) meta: Polynomial<'a>,
    pub(crate) lifted: Polynomial<'a>,
    pub(crate) tail: Polynomial<'a>,
    pub(crate) prime: Option<u32>,
    pub(crate) linear: usize,
    pub(crate) quadratic: usize,
}

/// 已完成的数值候选及其来源记录。记录需要按实际输入独立复核。
pub struct LowDegreeCandidates<'a> {
    pub(crate) proof: Proof<'a>,
    pub(crate) roots: Roots<'a>,
}

impl LowDegreeCandidates<'_> {
    /// 借出本次的根列表。
    pub fn roots(&self) -> &Roots<'_> { &self.roots }

    /// 借出本次覆盖记录，独立检查入口仍接收源多项式。
    pub fn coverage(&self) -> Coverage<'_, '_> {
        self.proof.view()
    }
}

impl Proof<'_> {
    pub(crate) fn view(&self) -> Coverage<'_, '_> {
        let Proof { g, q, k, meta, lifted, tail, prime, linear, quadratic } = self;
        Coverage { g, q, k, meta, lifted, tail, prime: *prime, linear: *linear, quadratic: *quadratic }
    }
}

pub(crate) struct Tables<'a> {
    pub(crate) proof: Proof<'a>,
    pub(crate) roots: Roots<'a>,
    pub(crate) p: Polynomial<'a>,
    pub(crate) a: Polynomial<'a>,
    pub(crate) b: Polynomial<'a>,
    pub(crate) c: Polynomial<'a>,
    pub(crate) tiny: [Polynomial<'a>; 7],
    pub(crate) narrow_a: &'a mut [u32],
    pub(crate) narrow_b: &'a mut [u32],
}

/// 按源输入有效长度 n 和每个系数幅值字宽计算低次工作区字数。
/// 数值槽 12n+20，外加两个长度 n 的模素数缓冲；另计源、Workspace 和控制描述。
pub fn low_degree_words(n: usize, width: usize) -> Result<usize> {
    let count = n.checked_mul(12).and_then(|x| x.checked_add(20)).ok_or_else(short)?;
    Polynomial::words(count, width)?.checked_add(n.checked_mul(2).ok_or_else(short)?).ok_or_else(short)
}

impl<'a> Tables<'a> {
    pub(crate) fn new(mut storage: &'a mut [u32], n: usize, ws: &Workspace<'_, '_>) -> Result<Self> {
        if storage.len() < low_degree_words(n, ws.width)? {
            return Err(short());
        }
        let proof = Proof {
            g: table(&mut storage, n, ws)?,
            q: table(&mut storage, n, ws)?,
            k: table(&mut storage, n, ws)?,
            meta: table(&mut storage, 2, ws)?,
            lifted: table(&mut storage, 2 * n, ws)?,
            tail: table(&mut storage, n, ws)?,
            prime: None,
            linear: 0,
            quadratic: 0,
        };
        let roots = Roots { values: table(&mut storage, 2 * n, ws)?, count: 0 };
        let p = table(&mut storage, n, ws)?;
        let a = table(&mut storage, n, ws)?;
        let b = table(&mut storage, n, ws)?;
        let c = table(&mut storage, n, ws)?;
        let tiny = [
            table(&mut storage, 3, ws)?, table(&mut storage, 3, ws)?,
            table(&mut storage, 3, ws)?, table(&mut storage, 3, ws)?,
            table(&mut storage, 2, ws)?, table(&mut storage, 2, ws)?, table(&mut storage, 2, ws)?,
        ];
        let (narrow_a, rest) = storage.split_at_mut(n);
        let (narrow_b, _) = rest.split_at_mut(n);
        Ok(Self { proof, roots, p, a, b, c, tiny, narrow_a, narrow_b })
    }
}

pub(crate) fn packed_factor(
    lifted: &Polynomial<'_>, index: usize, linear: usize,
    f: &mut Polynomial<'_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    let degree = if index < linear { 1 } else { 2 };
    f.clear(cancel)?;
    for i in 0..degree {
        f.set(i, &lifted.coefficient(index * 2 + i, cancel)?, cancel)?;
    }
    f.set(degree, &crate::dense::one(cancel)?, cancel)
}
