use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::cmp::Ordering;

pub type Vertex = [i64; 2];

/// @brief 线性归并两凸环的边向，生成一个严格逆时针闭子和。
/// @pre 两环为 P0 整点，逆时针严格凸，同向共线细分点已去除。
/// @post 起点为两环最低后最左的顶点之和；幅值至多 2·10⁹ nm，输出不重复闭合点。
/// @complexity m+n 次边向比较与 O(1) 控制。相同边向一次合并，跨极切口用半平面判别。
pub fn emit_convex_sum(
    a: &[Vertex],
    b: &[Vertex],
    cancel: CancellationToken<'_>,
    mut emit: impl FnMut(Vertex) -> Result<()>,
) -> Result<()> {
    let mut left = Ring::new(a, cancel)?;
    let mut right = Ring::new(b, cancel)?;
    let mut point = add(left.current(), right.current());
    while left.remaining != 0 || right.remaining != 0 {
        observe(cancel)?;
        emit(point)?;
        let order = match (left.vector(), right.vector()) {
            (Some(a), Some(b)) => compare(a, b),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => unreachable!(),
        };
        if order != Ordering::Greater {
            left.advance();
        }
        if order != Ordering::Less {
            right.advance();
        }
        point = add(left.current(), right.current());
    }
    Ok(())
}

struct Ring<'a> {
    points: &'a [Vertex],
    current: usize,
    remaining: usize,
}

impl<'a> Ring<'a> {
    fn new(points: &'a [Vertex], cancel: CancellationToken<'_>) -> Result<Self> {
        let mut index = 0;
        for (i, &[x, y]) in points.iter().enumerate() {
            observe(cancel)?;
            if [y, x] < [points[index][1], points[index][0]] {
                index = i;
            }
        }
        if points.len() < 3 {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        Ok(Self {
            points,
            current: index,
            remaining: points.len(),
        })
    }

    fn current(&self) -> Vertex {
        self.points[self.current]
    }
    fn next(&self) -> usize {
        (self.current + 1) % self.points.len()
    }
    fn vector(&self) -> Option<Vertex> {
        (self.remaining != 0).then(|| {
            let [x, y] = self.current();
            let [u, v] = self.points[self.next()];
            [u - x, v - y]
        })
    }
    fn advance(&mut self) {
        self.current = self.next();
        self.remaining -= 1;
    }
}

fn compare(a: Vertex, b: Vertex) -> Ordering {
    let half = |[x, y]: Vertex| y < 0 || (y == 0 && x < 0);
    half(a).cmp(&half(b)).then_with(|| {
        (i128::from(a[1]) * i128::from(b[0])).cmp(&(i128::from(a[0]) * i128::from(b[1])))
    })
}

fn add(a: Vertex, b: Vertex) -> Vertex {
    [a[0] + b[0], a[1] + b[1]]
}

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() {
        return Err(Error::new(ErrorCode::Cancelled));
    }
    Ok(())
}
