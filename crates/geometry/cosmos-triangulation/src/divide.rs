use super::{arena::Arena, geometry::{incircle, orientation}, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;

/// @brief Guibas–Stolfi §§8–9 的有限凸包分治，从下公切线合并到上公切线。
/// @pre 至少两点，按 (x,y) 严格递增，编号与当前点切片一致。
/// @complexity N 点 O(N log N) 时间和 O(N) 活动边槽，合并的候选只从毗邻环取得。
pub(super) fn build(
    arena: &mut Arena<'_>, points: &[Point], lo: u32, hi: u32, cancel: CancellationToken<'_>,
) -> Result<(u32, u32)> {
    observe(cancel)?;
    let length = hi - lo;
    if length <= 3 {
        let a = arena.make(lo, lo + 1)?;
        if length == 2 { return Ok((a, Arena::sym(a))); }
        let b = arena.make(lo + 1, lo + 2)?;
        arena.splice(Arena::sym(a), b);
        let turn = orient(points, lo, lo + 1, lo + 2);
        if turn == 0 { return Ok((a, Arena::sym(b))); }
        let c = arena.connect(b, a)?;
        return Ok(if turn > 0 { (a, Arena::sym(b)) } else { (Arena::sym(c), c) });
    }
    let mid = lo + length / 2;
    let (left, left_inner) = build(arena, points, lo, mid, cancel)?;
    let (right_inner, right) = build(arena, points, mid, hi, cancel)?;
    merge(arena, points, (left, left_inner, right_inner, right), cancel)
}

fn merge(
    arena: &mut Arena<'_>, points: &[Point], (mut left, mut li, mut ri, mut right): (u32, u32, u32, u32),
    cancel: CancellationToken<'_>,
) -> Result<(u32, u32)> {
    loop {
        observe(cancel)?;
        if side(points, arena, li, arena.org(ri)) > 0 { li = arena.lnext(li); }
        else if side(points, arena, ri, arena.org(li)) < 0 { ri = arena.onext(Arena::sym(ri)); }
        else { break; }
    }
    let mut base = arena.connect(Arena::sym(ri), li)?;
    if arena.org(li) == arena.org(left) { left = Arena::sym(base); }
    if arena.org(ri) == arena.org(right) { right = base; }
    loop {
        observe(cancel)?;
        let mut lc = arena.onext(Arena::sym(base));
        let mut rc = arena.oprev(base);
        let a = arena.dst(base);
        let b = arena.org(base);
        let left_valid = side(points, arena, base, arena.dst(lc)) < 0;
        let right_valid = side(points, arena, base, arena.dst(rc)) < 0;
        if left_valid {
            while circle(points, [a, b, arena.dst(lc), arena.dst(arena.onext(lc))]) > 0 {
                observe(cancel)?;
                let next = arena.onext(lc);
                arena.remove(lc)?;
                lc = next;
            }
        }
        if right_valid {
            while circle(points, [a, b, arena.dst(rc), arena.dst(arena.oprev(rc))]) > 0 {
                observe(cancel)?;
                let previous = arena.oprev(rc);
                arena.remove(rc)?;
                rc = previous;
            }
        }
        let left_valid = side(points, arena, base, arena.dst(lc)) < 0;
        let right_valid = side(points, arena, base, arena.dst(rc)) < 0;
        if !left_valid && !right_valid { break; }
        // 共圆时固定选左侧候选，严格入圆才删除已有边。
        base = if !left_valid || (right_valid && circle(points, [arena.dst(lc), arena.org(lc), arena.org(rc), arena.dst(rc)]) > 0) {
            arena.connect(rc, Arena::sym(base))?
        } else {
            arena.connect(Arena::sym(base), Arena::sym(lc))?
        };
    }
    Ok((left, right))
}

fn side(points: &[Point], arena: &Arena<'_>, edge: u32, vertex: u32) -> i128 {
    orient(points, arena.org(edge), arena.dst(edge), vertex)
}

fn orient(points: &[Point], a: u32, b: u32, c: u32) -> i128 {
    orientation(points[a as usize], points[b as usize], points[c as usize])
}

fn circle(points: &[Point], corners: [u32; 4]) -> i128 {
    let [a, b, c, d] = corners.map(|id| points[id as usize]);
    incircle(a, b, c, d)
}
