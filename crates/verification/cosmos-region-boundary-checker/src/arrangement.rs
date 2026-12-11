use crate::{error::{observe, rejected, require}, source::{Material, UNSET, slot}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::MaterialMember::{Inside, Outside};

/// 全部细分开边都由已检真面决定是否选入，候选为空也执行本遍历。
/// 对一条选中入边沿已检左后继绕终点逆扫，跨越内外均为材料的分支；到达的选中出边
/// 结束同一个连续内部扇区。每个扇区只由其选中入边访问，H 条半边上总时间 O(H)。
pub(super) fn successors(material: &Material<'_>, next: &mut [u64], cancel: CancellationToken<'_>) -> Result<usize> {
    let skeleton = material.faces().components();
    let mut count = 0;
    for (edge, entry) in next.iter_mut().enumerate() {
        observe(cancel)?;
        *entry = UNSET;
        let half = 2 * edge;
        let selected = match material.half_edge_members(half).ok_or_else(rejected)? {
            [Inside, Outside] => half,
            [Outside, Inside] => half ^ 1,
            _ => continue,
        };
        let mut incoming = selected;
        for _ in 0..skeleton.half_edge_count() {
            observe(cancel)?;
            let outgoing = skeleton.half_edge(incoming).ok_or_else(rejected)?.left_next;
            match material.half_edge_members(outgoing).ok_or_else(rejected)? {
                [Inside, Inside] => incoming = outgoing ^ 1,
                [Inside, Outside] => { *entry = slot(outgoing)?; break; }
                _ => return Err(rejected()),
            }
            require(incoming != selected)?;
        }
        require(*entry != UNSET)?;
        count += 1;
    }
    Ok(count)
}
