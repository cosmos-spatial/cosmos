//! 同一完整 Source 门槛夹具已接实际私有入口；保留原反例和诊断身份。

extern crate std;

use std::io::Write;
use crate::u64_cost::{leaves, source};
use crate::u64_cost::leaves::Leaves;

/// 从真实完整 Leaves 仅注入 read 边界；输入不可形成时仍返回 None。
/// 不改变 new/len 的来源字段；完整 Source.key 的非零父费用因此溢出。
/// 时间和空间均为 O(1)，无分配、借用逃逸或共享状态。
const fn poisoned_leaves() -> Option<Leaves> {
    match leaves::compute() {
        None => None,
        Some(mut leaf) => {
            leaf.read = u64::MAX;
            Some(leaf)
        }
    }
}

/// 直接观察实际私有投影的 Some/None；不生成第二套报价或凭据。
/// 完整来源失败必须拒绝；O(1)，无分配或共享状态。
const fn subject(input: Option<Leaves>) -> Option<()> {
    match super::from_leaves::<u8>(input) {
        Some(_) => Some(()),
        None => None,
    }
}

#[test]
fn complete_source_failure_must_reject_preflight() {
    let clean = leaves::compute()
        .expect("夹具前件：真实 Leaves 必须可形成");
    assert!(
        source::compute::<u8>(&clean).is_some(),
        "夹具前件：正常完整 SourceCosts 必须可形成",
    );
    const CLEAN: Option<()> = subject(leaves::compute());
    assert_eq!(CLEAN, Some(()), "夹具前件：正常输入必须被接受");

    let poisoned = poisoned_leaves()
        .expect("夹具前件：单字段注入必须保留完整 Leaves");
    assert!(
        source::compute::<u8>(&poisoned).is_none(),
        "夹具前件：未选中 Source 链必须真实受检失败",
    );
    const POISONED: Option<()> = subject(poisoned_leaves());

    // 保留历史 READY 身份；仅在真实前件成立后输出并刷新，当前污染结果必须为 None。
    let mut output = std::io::stdout().lock();
    writeln!(output,
        "INDEX_SOURCE_PREFLIGHT_RED_READY clean_leaves=Some clean_source=Some clean_subject={CLEAN:?} poisoned_read={} poisoned_source=None poisoned_subject={POISONED:?}",
        poisoned.read,
    ).expect("夹具前件：READY 写入必须成功");
    output.flush().expect("夹具前件：READY 刷新必须成功");
    drop(output);

    assert_eq!(
        POISONED,
        None,
        "完整 Source 来源失败必须使账前投影返回 None",
    );
}
