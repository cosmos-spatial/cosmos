//! 首一归一、平方自由分解和低次覆盖的生产调度。

use crate::{
    LowDegreeCandidates, Polynomial, Workspace,
    arithmetic::derivative_into,
    coverage::{Tables, packed_factor},
    dense::one,
    lift::lift,
    modulus::choose_modulus,
    modular::{reduce_monic, residues},
    normalize::normalize,
    prime::{self, Prime},
    recombine::collect,
    seed::enumerate,
    square_free::{invariant, square_free},
};
use cosmos_foundation::Result;

/// 全部有理及实二次候选，保留其可独立复核的低次覆盖。
/// 源为非零有理稠密多项式，非零常数产生空根集。先消去重复因子，次数≤2 直接判别。
/// 其余只在 2..=prime_limit 搜索确证好素数，再做低次提升和三类重组。
/// 需要 low_degree_words(source.len(), width) 个初始化字，源及 Workspace 另计。
/// 素数窗口不足、容量失败及取消不交付根集合。无分配，工作和结果按独占借用隔离。
pub fn low_degree_candidates<'a>(
    source: &Polynomial<'_>, prime_limit: u32, storage: &'a mut [u32], ws: &mut Workspace<'_, '_>,
) -> Result<LowDegreeCandidates<'a>> {
    let cancel = ws.cancel;
    let n = source.len(cancel)?;
    let Tables { mut proof, roots, mut p, mut a, mut b, mut c, mut tiny, narrow_a, narrow_b } =
        Tables::new(storage, n, ws)?;
    normalize(source, &mut p, &mut proof.meta, &mut a, &mut tiny[0], ws)?;

    // 首一 P 在一个素数下平方自由即保证特征零平方自由，省去通常不必要的有理 Euclid。
    let mut square_free_direct = n == 1;
    for prime in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
        if square_free_direct || prime > prime_limit {
            break;
        }
        let field = Prime(prime);
        let a = field.write(&p, narrow_a, cancel)?;
        let b = prime::derivative(&narrow_a[..a], narrow_b, field, cancel)?;
        square_free_direct = prime::coprime(&mut narrow_a[..a], &mut narrow_b[..b], field, cancel)?;
    }
    if square_free_direct {
        proof.g.set(0, &one(cancel)?, cancel)?;
        proof.q.copy_from(&p, cancel)?;
        derivative_into(&p, &mut proof.k, ws)?;
    } else {
        square_free(&p, &mut proof.g, &mut proof.q, &mut proof.k, [&mut a, &mut b, &mut c], ws)?;
    }

    if proof.q.len(cancel)? > 3 {
        let prime = prime::choose(&proof.q, &proof.k, prime_limit, narrow_a, narrow_b, cancel)?;
        proof.prime = Some(prime.0);
        let k = choose_modulus(&proof.q, prime, &mut proof.meta, ws)?;
        let count = prime.write(&proof.q, narrow_a, cancel)?;
        let derivative = prime::derivative(&narrow_a[..count], narrow_b, prime, cancel)?;
        let [f, _, _, _, m, r, next] = &mut tiny;
        let mut index = 0usize;
        let (linear, quadratic) = enumerate(&narrow_a[..count], prime, cancel, |seed| {
            let inverse = seed.cofactor_inverse(&narrow_b[..derivative], prime, cancel)?;
            lift(&proof.q, seed, prime, k, inverse, f, [m, r, next], ws)?;
            for i in 0..seed.degree {
                let c = f.coefficient(i, cancel)?;
                proof.lifted.set(index * 2 + i, &c, cancel)?;
            }
            index += 1;
            Ok(())
        })?;
        proof.linear = linear;
        proof.quadratic = quadratic;
        let m_value = proof.meta.coefficient(1, cancel)?;
        let modulus = m_value.numerator().magnitude();
        residues(&proof.q, modulus, &mut proof.tail, ws)?;
        for i in 0..index {
            packed_factor(&proof.lifted, i, linear, f, cancel)?;
            reduce_monic(&mut proof.tail, f, modulus, Some(&mut a), ws)?;
            if !proof.tail.is_zero(cancel)? {
                return Err(invariant());
            }
            core::mem::swap(&mut proof.tail, &mut a);
        }
    }
    let mut completed = LowDegreeCandidates { proof, roots };
    let [f, g, product, centered, ..] = &mut tiny;
    // 分开借用已完成的记录与写入中的根槽，任一步失败即回收整个借用结果。
    let proof = completed.proof.view();
    collect(proof, &mut completed.roots, [f, g, product, centered, &mut a], ws)?;
    Ok(completed)
}
