use crate::{CancellationToken, Region, Result};
use core::mem::size_of;

pub use cosmos_region_boundary::DiskContactKind;
pub use cosmos_region_boundary_checker::{Disk, DiskContact, DiskContactCost, DiskContacts};

/// 列出同一平面上整批闭圆盘的全部相交关系。结果自持，原输入可以在返回后释放。
pub fn disk_contacts(input: &[Disk]) -> Result<DiskContacts> {
    disk_contacts_with_cancel(input, CancellationToken::empty())
}

/// @brief 可取消的批量闭圆盘关系查询。每个不同来源的相交对只返回一次。
/// @pre 圆心为同一 P0 坐标系的合法 `Point`，直径为整纳米，输入在调用期间只读。
/// @post 命中中的两个序号是从零开始的原输入位置，较小者在前。结果行间顺序不构成合同。
/// 直径为零的输入表示二维正则空材料。相同圆心和直径的两个非空输入仍分别参与。
/// @complexity N 个输入、B 个正直径闭盒对、K 个命中。时间 O((N+B) log(N+1))，存储 O(N+K)。
/// @note 奇数直径保留精确半纳米半径。真实候选和结果可二次增长，受单次调用预算约束。
/// @thread_safety 使用调用私有账目。失败或已观察到取消时回收暂存与未发布结果。
pub fn disk_contacts_with_cancel(input: &[Disk], cancel: CancellationToken<'_>) -> Result<DiskContacts> {
    let control = size_of::<([&[Disk]; 4], [CancellationToken<'_>; 4], [Result<DiskContacts>; 4], u64)>() as u64;
    cosmos_region_boundary_checker::publish_disk_contacts(input, cancel, control)
}

/// 求同一平面上全部闭圆盘的二维正则并集。
pub fn union_disks(input: &[Disk]) -> Result<Region> {
    union_disks_with_cancel(input, CancellationToken::empty())
}

/// @brief 求整批异径闭圆盘的二维正则并集，支持取消。
/// @pre 圆心为同一 P0 坐标系中的已准入点，直径以整纳米表示。
/// @post 零直径贡献空材料。返回自持规范区域，保持解析圆弧和真实交点，可继续参与布尔。
/// @complexity N 个输入、B 个闭盒对。稀疏匹配以 O((N+B) log(N+1)) 次索引与定域精确比较处理。
/// 其他输入按实际排列事件和非零绕数填充成本计量。
/// @note 奇数直径保留半纳米半径。圆的极点不受 P0 输入点范围限制。
/// @thread_safety 独占单次调用的账目和暂存。实际失败或取消时回收未发布载荷。
pub fn union_disks_with_cancel(input: &[Disk], cancel: CancellationToken<'_>) -> Result<Region> {
    let control = size_of::<([&[Disk]; 4], [CancellationToken<'_>; 4], [Result<Region>; 4], u64)>() as u64;
    cosmos_region_boundary_checker::publish_disk_union(input, cancel, control).map(Region)
}
