//! 由一个真点恢复正分母及其相对目标参考点的两个分子。

use super::{Source, value::{Value, Work}};
use crate::{arc_profile, segment_profile::{self, Square}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

pub(super) struct Offset {
    pub l: [Value; 2],
    pub d: Value,
    pub delta: usize,
}

fn invalid() -> Error { Error::new(ErrorCode::ContractMismatch) }

impl Source {
    /// 底根为正时给出该根。无底根时沿用零掩码，不为零值引入虚设的根。
    pub(super) fn base(self) -> Option<i128> {
        match self {
            Self::Line(_, t) if t.square.v != 0 => Some(t.square.r),
            Self::Circular { root, .. } if root.form.h != 0 => Some(root.form.r),
            _ => None,
        }
    }

    /// @brief 以本次源参数唯一的底根重建独占行表，回调退出后不保留任何行号。
    pub(super) fn evaluate(
        self, words: &mut [u32], rows: usize, width: usize, cancel: CancellationToken<'_>,
        f: impl FnOnce(&mut Work<'_, '_, '_>, usize) -> Result<core::cmp::Ordering>,
    ) -> Result<core::cmp::Ordering> {
        let base = self.base();
        let mask = usize::from(base.is_some());
        let leaf = segment_profile::Leaf::new(base.unwrap_or(1));
        let roots = [&leaf.value(cancel)?];
        let mut w = Work::new(words, rows, &roots[..mask], width, cancel)?;
        f(&mut w, mask)
    }

    /// @brief 得到 L=D(P−O)，D 严格正。根按实际符号展开，分支次序与行程比较一致。
    /// @pre 原始路径和参数均已校验，mask 对应本参数唯一底根。行号只属于 w。
    /// @post 直段保留静止源，圆图在接缝保持同一真值。错误与取消不发布局部表达式。
    /// @complexity 直段至多 22 行，圆图至多 52 行，无共享存储或跨调用借用。
    pub(super) fn offset(
        self, o: [i128; 2], w: &mut Work<'_, '_, '_>, mask: usize, cancel: CancellationToken<'_>,
    ) -> Result<Offset> {
        let zero = w.integer(0)?;
        match self {
            Self::Line([a,b], t) => {
                if t.d <= 0 || !(-1..=1).contains(&t.branch) { return Err(invalid()); }
                let delta = segment_profile::row(w, t.square, mask, cancel)?;
                let d = Value { a: segment_profile::row(w, Square::integer(t.d), 0, cancel)?, b: zero };
                let num = Value {
                    a: segment_profile::row(w, Square::integer(t.n), 0, cancel)?,
                    b: w.integer(i32::from(t.branch))?,
                };
                let [u,v] = [a,b].map(|p| [i128::from(p.x()), i128::from(p.y())]);
                let mut axis = |i: usize| {
                    let origin = d.scale(w, u[i]-o[i], cancel)?;
                    let travel = num.scale(w, v[i]-u[i], cancel)?;
                    origin.add(w, travel)
                };
                Ok(Offset { l: [axis(0)?, axis(1)?], d, delta })
            }
            Self::Circular { center, u, w: tangent, root } => {
                let f = arc_profile::expand(w, root, mask, zero, cancel)?;
                let t = Value { a: f.n, b: w.integer(i32::from(root.branch))? };
                let dd = Value { a: w.mul(f.d, f.d)?, b: zero };
                let tt = t.square(w, f.delta)?;
                let d = dd.add(w, tt)?;
                let cosine = dd.sub(w, tt)?;
                let dt = t.times(w, f.d)?;
                let sine = dt.add(w, dt)?;
                let mut axis = |i: usize| {
                    let shift = center[i].checked_sub(o[i]).ok_or_else(invalid)?;
                    let origin = d.scale(w, shift, cancel)?;
                    let along = cosine.scale(w, u[i], cancel)?;
                    let across = sine.scale(w, tangent[i], cancel)?;
                    origin.add(w, along)?.add(w, across)
                };
                Ok(Offset { l: [axis(0)?, axis(1)?], d, delta: f.delta })
            }
        }
    }
}
