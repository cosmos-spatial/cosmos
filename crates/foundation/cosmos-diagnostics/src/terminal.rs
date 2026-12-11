//! 同次事实的具名safe报告机制；三个unsafe传播点沿受信平台与库内借用闭合。

use cosmos_foundation::ErrorCode;
use crate::{facts::{TerminalFailureFacts, Cleanup}, ReportOutcome, FormOutcome,
    record::{form::{form_selected, RECORD_CAPACITY}},
    ucrt::{api::{Backend, Ucrt}, write::write_with}};

/// 仅取消且无非取消清理错误时静默；不轮询外部状态，不取得后端。
/// 两个ErrorCode值各有完整局部槽；显式枚举match不调用派生PartialEq链。
/// 时间和额外空间O(1)，只读取自持分类，不保存引用。
pub(crate) fn is_normal_cancellation(facts: &TerminalFailureFacts) -> bool {
    let cleanup = &facts.cleanup;
    let original_code = facts.original.error.code;
    let cancelled = match original_code {
        ErrorCode::Cancelled => true,
        _ => false,
    };
    let cleanup_failed = match cleanup {
        Cleanup::ErrorReturned(error) => {
            let cleanup_code = error.error.code;
            match cleanup_code {
                ErrorCode::Cancelled => false,
                _ => true,
            }
        }
        _ => false,
    };
    cancelled && !cleanup_failed
}

/// 形成固定中文UTF-8记录并至多调用一次具名UCRT后端。
///
/// 正常取消在建立2048字节报告数组前静默；形成失败不输出残留。
/// 后端任何返回都结束本次报告，写入开始后不再形成简化记录。
/// 不选择或替换原业务Error，不接管清理/发布；提供者维护事实真实性及
/// 唯一终止边界。时间O(k)+平台IO，k<=2048；固定存储和完整控制由
/// terminal_failure_report_control_cost覆盖，调用者另计facts本体。
/// 同步同流串行，等待无固定界；不保存事实或缓冲引用。
///
/// 输出/恢复支持限稳定new-mode=0、兼容UTF-8窄binary及稳定关联配置；
/// 库不改宿主设置，单次query=0不证明全期稳定。支持域外可失败、编码改变
/// 或由CRT处理器终止，不因此称语言UB或恢复成功。机器栈另核。
pub fn report_terminal_failure(facts: &TerminalFailureFacts) -> ReportOutcome {
    let mut api = Ucrt;
    let api_ref = &mut api;
    // Safety：本入口只选定具名Ucrt，八ABI/同实例同步/同FILE锁和普通出口
    // 配对解锁由既有worker承担。下层自行建立初始化且独占的局部记录，
    // 借用覆盖写/刷/解锁，不与CRT可写缓冲别名。CRT/appstate、FILE/锁、
    // 合法缓冲及同步I/O关联的共同生命周期沿已批§17～18平台边界；主动
    // 拆卸方和外部unsafe安装者维护原有设施不变量，不转嫁给safe事实调用者。
    // 库不注册/引入回调、不迁移上下文；CRT处理器仍须遵守非unwind ABI、
    // 不跨Rust帧longjmp及活动对象/locale/thread/fiber/FLS的共同义务。
    // mode0及编码配置是输出/恢复支持，未冒充隐藏内存安全前件。
    let outcome = unsafe { report_with(facts, api_ref) };
    outcome
}

/// 取消判定后才建立唯一报告数组，不经公开形成入口重复判定。
///
/// # Safety
/// backend满足Backend自身同步/对象合同；真实实例沿具名平台共同不变量。
/// 不得非法拆卸或切换活动执行上下文；外部处理器保持ABI和活动对象合同。
pub(crate) unsafe fn report_with<B: Backend>(facts: &TerminalFailureFacts, backend: &mut B) -> ReportOutcome {
    let cancelled = is_normal_cancellation(facts);
    if cancelled { return ReportOutcome::SuppressedCancellation; }
    let mut buffer = [0u8; RECORD_CAPACITY];
    let output: &mut [u8] = &mut buffer;
    // Safety：本父初始化并独占整数组，output不与外部可写流缓冲重叠，且
    // 同步子调用结束前持续保活；Backend及共同上下文义务原样传入。
    // 下层只借完整成功前缀，在唯一后端返回前不复用/销毁数组。
    let outcome = unsafe { report_in_buffer_with(facts, output, backend) };
    outcome
}

/// 已选中错误的真实存储编排；验证可借真实小容量触发一次简化。
///
/// # Safety
/// backend满足Backend和受信平台共同生命周期/同步合同；output的独占
/// 初始化存储与外部可写流缓冲不重叠，保活到同流解锁，不迁移活动上下文。
pub(crate) unsafe fn report_in_buffer_with<B: Backend>(facts: &TerminalFailureFacts, output: &mut [u8], backend: &mut B) -> ReportOutcome {
    let formed = form_selected(facts, output);
    match formed {
        FormOutcome::SuppressedCancellation => ReportOutcome::SuppressedCancellation,
        FormOutcome::NotFormed { detailed, simplified } => ReportOutcome::NotFormed { detailed, simplified },
        FormOutcome::Formed { bytes, kind } => {
            // Safety：form_selected仅在完整成功后给出非空、初始化且范围有效
            // 的共享前缀；其独占来源/借用使底层同步读取期间不能被本库改写，
            // 缓冲不与CRT可写范围重叠且保持至解锁。Backend前件逐层保持，
            // write_with负责同实例门禁/同流guard。此后直接分类返回，没有
            // 再形成、补写、重试或第二次后端调用；正常失败不覆盖原Error。
            let outcome = unsafe { write_with(bytes, backend) };
            ReportOutcome::BackendFinished { kind, outcome }
        }
    }
}
