use super::{api::{Backend, Ucrt}, locked::LockedFile};
use crate::StderrOutcome;

/// 同步输出一条预形成记录；空条或门禁失败静默停止，不修改原始业务错误。
///
/// 不拥有、复制、缓存或认证 bytes；借用保持到解锁。短写不刷、不补写，
/// 完整写才刷一次；普通持锁出口恰好解锁一次。COSMOS 控制时间/额外空间 O(1)，
/// 字节存储由消费者持续计量；平台内部共享成本与机器栈不含在此控制费用中。
///
/// # Safety
/// 仅限具名x86_64-pc-windows-msvc动态Release UCRT/同appstate；CRT、标准流
/// 对象及同步设施处于合法生命周期。外部缓冲及同步I/O关联满足存储、初始化、
/// 别名、保活及完成合同，bytes不与可写流缓冲重叠；所有无锁访问遵守同FILE
/// 的共同纪律。不得非法拆卸、使活动对象失效或切换活动thread/fiber/FLS。
/// 外部处理器不得跨非unwind ABI展开、跨Rust帧longjmp或破坏活动对象、
/// locale调用状态及上下文。库保证slice/errno有效范围及普通持锁出口配对解锁。
/// 合法同步关闭、模式改变或重关联不一概视为语言UB；非法外部安装仍由安装者负责。
///
/// # 输出与恢复支持
/// 首版要求稳定new-mode=0、兼容UTF-8窄binary及关联/配置稳定，库不改宿主设置。
/// 单次query=0不证明全期模式；COSMOS不引入回调不等于CRT不调用处理器。
/// 支持域外可失败、编码改变或终止，退出期间不保证送达；CRT abort/SEH/
/// 强制终止不由guard恢复。本接口仍为unsafe低层，不签发部署凭据。
pub unsafe fn try_write_preformed_record(bytes: &[u8]) -> StderrOutcome {
    let mut api = Ucrt;
    let api_ref = &mut api;
    // Safety：直接传递公开调用者承担的全部宿主前件；Ucrt 满足 Backend 义务。
    let outcome = unsafe { write_with(bytes, api_ref) };
    outcome
}

/// 执行生产/替身共用门禁；引用及控制槽与费用逐项对应。
///
/// # Safety
/// api满足Backend实现义务和公开入口Safety中的共同对象/缓冲/同步关联合同。
/// bytes借用覆盖至同流解锁；guard不逃逸，不非法切换活动上下文。
/// 稳定mode0、兼容UTF-8窄binary及配置稳定另属输出/恢复支持条件。
pub(crate) unsafe fn write_with<B: Backend>(bytes: &[u8], api: &mut B) -> StderrOutcome {
    let len = bytes.len();
    let empty = len == 0;
    if empty { return StderrOutcome::EmptyRecord; }
    // Safety：Backend 实现义务和本函数调用前件提供 CRT/上下文寿命。
    let mode = unsafe { api.query_new_mode() };
    let mode_rejected = mode != 0;
    if mode_rejected { return StderrOutcome::ModeRejected; }
    let mut saved_errno = 0;
    let saved_ptr = &raw mut saved_errno;
    // Safety：指针仅指向本次同步调用可写且存活的本地c_int槽，保持同上下文。
    let read_status = unsafe { api.get_errno(saved_ptr) };
    let read_failed = read_status != 0;
    if read_failed { return StderrOutcome::ErrnoReadFailed; }
    // Safety：仅恢复成功取得的原 errno，保持同一实例和执行上下文。
    let set_status = unsafe { api.set_errno(saved_errno) };
    let set_failed = set_status != 0;
    if set_failed { return StderrOutcome::ThreadStateFailed; }
    // Safety：成功set建立具名PTD前件；固定索引2，CRT标准对象共同寿命保持。
    let stream = unsafe { api.iob(2) };
    let unavailable = stream.is_null();
    if unavailable { return StderrOutcome::StreamUnavailable; }
    let buffer = bytes.as_ptr();
    let c_buffer = buffer.cast();
    let outcome;
    {
        // Safety：非空同实例流与宿主有效流前件成立，guard 不逃逸。
        let mut guard = unsafe { LockedFile::acquire(api, stream) };
        let guard_ref = &mut guard;
        // Safety：借用中的 slice 保证 len 字节可读；同流锁保持至内层结束。
        outcome = unsafe { guard_ref.write_and_flush(c_buffer, len) };
    }
    outcome
}
