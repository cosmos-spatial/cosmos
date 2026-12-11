//! 完整拆解槽、标准接口边界、Frozen包装及释放父，不复制下层私有公式。
use crate::cost::arithmetic::{frame,size};
use super::types::*;
/// 完整Result、成功匹配/外层对象及错误绑定；仅const描述，无运行期父。
pub(super) const fn ar<Y>()->Option<u64> {frame(&[(1,size::<R<Y>>()),(2,size::<Y>()),(1,size::<E>())],&[])}
/// 完整Option、成功匹配/外层对象及None错误；未知和零倍未知严格传播。
pub(super) const fn ao<Y>()->Option<u64> {frame(&[(1,size::<Option<Y>>()),(2,size::<Y>()),(1,size::<E>())],&[])}
/// 完整拥有返回、成功两槽及失败tuple/Error/owner；不表示已执行释放。
pub(super) const fn af<Y,Z>()->Option<u64> {frame(&[(1,size::<FR<Y,Z>>()),(2,size::<Y>()),(1,size::<(E,Z)>()),(1,size::<E>()),(1,size::<Z>())],&[])}
pub(super) const fn split_mut()->Option<u64> {frame(&[(1,size::<M>()),(1,size::<U>()),(1,size::<Option<MM>>())],&[])}
pub(super) const fn split_ro()->Option<u64> {frame(&[(1,size::<L>()),(1,size::<U>()),(1,size::<Option<LL>>())],&[])}
pub(super) const fn zslice()->Option<u64> {frame(&[(1,size::<Zr>()),(1,size::<&cosmos_memory::OwnedBuffer<u32,cosmos_memory::Frozen>>()),(1,size::<L>())],&[])}
pub(super) const fn zcap()->Option<u64> {frame(&[(1,size::<Zr>()),(1,size::<&cosmos_memory::OwnedBuffer<u32,cosmos_memory::Frozen>>()),(1,size::<U>())],&[])}
pub(super) const fn drop_held<Y>()->Option<u64> {frame(&[(1,size::<Y>()),(1,size::<()>())],&[])}
pub(super) const fn auxiliaries()->[Option<u64>;9] {[zslice(),zcap(),drop_held::<W>(),drop_held::<F>(),drop_held::<A>(),drop_held::<Z>(),drop_held::<K>(),drop_held::<P>(),drop_held::<V>()]}
