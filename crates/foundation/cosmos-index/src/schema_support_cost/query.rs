use super::{aggregate, inputs, U64SchemaSupportCosts};

/// 查询具名u64 schema的五组低层控制链上界，单位为字节。
///
/// V/E仅用于实际Domain及Position布局，无值、trait或生命周期前件。准确
/// 覆盖清单见各字段；任一共享组、尺寸换算或受检加乘无法表示即返回None，
/// 不返回部分记录、不饱和或改零。时间和辅助空间O(1)，无分配、回调、
/// unsafe、借用逃逸或共享状态；整数尺寸使用精确受检运算，无几何近似。
///
/// COSMOS具名消费者须在const/inline const中组成最终费用，运行期仅读常量。
/// const fn本身仍可在运行期调用；该求值的辅助表和帧不包含在返回报价内。
/// 每个新父帧仍须独立增加H+max，多个同时存活对象不能共用一个费用槽；
/// 返回值不签发资源准入、业务来源或Checker资格，也不是完整入口成本。
pub const fn u64_schema_support_costs<V, E>() -> Option<U64SchemaSupportCosts> {
    aggregate::compute(take_cost!(inputs::compute::<V,E>()))
}
