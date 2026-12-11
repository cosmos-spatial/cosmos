//! 本机 1.99.1 安全标准接口到具名 intrinsic 的完整对象链。
//! 源码位置见 crate README；指针仅用于 size_of，不执行裸指针或 unsafe。
//! intrinsic 是明确 TCB 终点；本描述不是机器栈/ABI/spill 上界。

use super::arithmetic::{frame, size};

pub(crate) const fn ptr_intrinsic() -> Option<u64> {
    frame(&[(1,size::<*const [u32]>()),(1,size::<usize>())], &[])
}

pub(crate) const fn metadata(child: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<*const [u32]>()),(1,size::<usize>())], &[child])
}

pub(crate) const fn len(child: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<&[u32]>()),(1,size::<*const [u32]>()),(1,size::<usize>())], &[child])
}

pub(crate) const fn len_cost() -> Option<u64> { len(metadata(ptr_intrinsic())) }

pub(crate) const fn get_intrinsic() -> Option<u64> {
    frame(&[(1,size::<&[u32]>()),(1,size::<usize>()),(1,size::<&u32>())], &[])
}

pub(crate) const fn index(children: &[Option<u64>; 2]) -> Option<u64> {
    frame(&[(2,size::<usize>()),(1,size::<&[u32]>()),(1,size::<bool>()),
        (1,size::<&u32>()),(1,size::<Option<&u32>>())], children)
}

pub(crate) const fn get(child: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<&[u32]>()),(1,size::<usize>()),(1,size::<Option<&u32>>())], &[child])
}

pub(crate) const fn get_cost() -> Option<u64> { get(index(&[len_cost(), get_intrinsic()])) }

pub(crate) const fn ctlz() -> Option<u64> { frame(&[(2,size::<u32>())], &[]) }

pub(crate) const fn leading(child: Option<u64>) -> Option<u64> { frame(&[(3,size::<u32>())], &[child]) }

pub(crate) const fn leading_cost() -> Option<u64> { leading(ctlz()) }
