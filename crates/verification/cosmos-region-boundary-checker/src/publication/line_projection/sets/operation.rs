/// 两种操作均保证非空连通分量是闭区间，允许退化为单点。
#[derive(Clone, Copy)]
pub(super) enum Operation {
    Union,
    Intersection,
}
