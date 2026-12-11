//! 新safe事实报告的唯一真实场景；准备设施的分配在计量宿主之外。

use std::{sync::mpsc, thread, time::{Duration, Instant}};
use cosmos_foundation::{Error, ErrorCode, ErrorStage};
use cosmos_runtime::{LedgerSnapshot, LedgerState, resource_entry_control_cost};
use cosmos_diagnostics::*;
use super::{fixture_error::FixtureError, linkage, setup, scenario::Scenario,
    protocol::{self, Event}, protocol_tag::Tag, resource, cost};

fn facts() -> TerminalFailureFacts {
    TerminalFailureFacts {
        original: ErrorFacts {
            error: Error { code: ErrorCode::CandidateRejected,
                stage: Some(ErrorStage::CandidateValidation), input_index: Some(71) },
            stage_if_absent: MissingFact::Unavailable, index_if_absent: MissingFact::Unavailable,
        },
        operation: Operation::GraphRenumbering, module: Module::GraphOps, site: Site::Validation,
        position: Position::NotApplicable, trigger: Trigger::CandidateCheck,
        input: Input::GraphEndpoints { declared_vertices: NumberFact::Known(0),
            sources_len: NumberFact::Known(0), targets_len: NumberFact::Known(0) },
        resource: Resource::Unavailable, publication: Publication::NotPublished,
        cleanup: Cleanup::Unavailable,
    }
}

pub fn expected_control() -> Result<u64, FixtureError> {
    let fixed = cost::host_static_control_cost().ok_or(FixtureError::Cost)?;
    let runtime = resource_entry_control_cost::<u8>().map_err(|_| FixtureError::Cost)?;
    fixed.checked_add(runtime).ok_or(FixtureError::Cost)
}

/// 独立直接列合同文字，未调用生产形成器生成expected；E来自已独参核验报价。
pub fn expected_record() -> Result<String, FixtureError> {
    let e = expected_control()?;
    Ok(format!(concat!(
        "[CDGK-DIAG/1 BEGIN] 终止路径发生错误\n",
        "原因: 候选未通过检查 [ErrorCode::CandidateRejected=8]\n",
        "操作: 来源图重编号 [Operation::GraphRenumbering]\n",
        "模块: cosmos-graph-ops\n",
        "报告边界: 独立检查 [Site::Validation]\n",
        "原始阶段: 候选检查 [ErrorStage::CandidateValidation=4]\n",
        "原始输入索引(从0起): 71\n",
        "观察位置: 不适用 [Position::NotApplicable]\n",
        "清理: 未取得动态存储 [Cleanup::NoStorageAcquired]\n",
        "触发依据: 候选检查未通过 [Trigger::CandidateCheck]\n",
        "相关输入: 图端点列 [Input::GraphEndpoints]\n",
        "声明顶点数: 0\n起点列项数: 0\n终点列项数: 0\n",
        "资源上下文: 真实账目与动态规划 [Resource::ObservedWithPlan]\n",
        "账目状态: 打开 [LedgerStateFact::Open]\n",
        "快照时点: 清理后 [SnapshotMoment::AfterCleanup]\n",
        "账目B_字节(B): 0\n账目E_字节(B): {e}\n账目U_字节(B): {e}\n",
        "账目P_字节(B): 0\n账目R_字节(B): {e}\n账目H_字节(B): {e}\n账目L_字节(B): {e}\n",
        "当前请求字节(B): 不适用\n规划动态峰值字节(B): 0\n",
        "发布: 尚未发布 [Publication::NotPublished]\n",
        "[CDGK-DIAG/1 END]\n"
    ), e = e))
}

fn receive(receiver: &mpsc::Receiver<Event>, tag: Tag) -> Result<(), FixtureError> {
    match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_| FixtureError::Timeout)?? {
        Some(frame) if frame.tag == tag && frame.len == 0 => Ok(()),
        _ => Err(FixtureError::Protocol),
    }
}

pub fn run() -> Result<(), FixtureError> {
    // Safety：父在本配置运行前核新产物普通eager八IAT/生产调用，同模块保活，
    // 本子无hook/delay/unload；helper仅查询地址归属。
    let evidence = unsafe { linkage::capture_imports() }?;
    // Safety：首次stderr IO/线程前固定本子窄binary及全缓冲，存储保活至exit；
    // 前缀不刷，之后不再改变流、fd、模式、处理器或缓冲。
    unsafe { setup::prepare(Scenario::Prefix, &evidence) }?;
    let facts = facts();
    let original = facts.original.error;
    let (sender, receiver) = mpsc::sync_channel(8);
    let reader = thread::spawn(move || protocol::reader(std::io::stdin(), sender));
    let mut stdout = std::io::stdout();
    protocol::send(&mut stdout, Tag::Ready, &linkage::encode(&evidence))?;
    receive(&receiver, Tag::Go)?;
    let result = resource::run_admitted(facts).map_err(|_| FixtureError::Resource)?;
    let e = expected_control()?;
    if result.original != original || result.report != (ReportOutcome::BackendFinished {
        kind: RecordKind::Detailed, outcome: StderrOutcome::WrittenAndFlushed,
    }) || result.resources != (LedgerSnapshot {
        state: LedgerState::Sealed, borrowed: 0, exit: e, used: e, pending: 0,
        reserved: e, high_water: e, limit: e,
    }) { return Err(FixtureError::Resource); }
    let done = format!("original={:?}; report={:?}; resources={:?}; admitted_E={e}; raw_open_projection=1; after_cleanup=1; no_storage_acquired=1; planned_D=0",
        result.original, result.report, result.resources);
    protocol::send(&mut stdout, Tag::Done, done.as_bytes())?;
    receive(&receiver, Tag::Exit)?;
    match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_| FixtureError::Timeout)?? {
        None => {}
        Some(_) => return Err(FixtureError::Protocol),
    }
    let until = Instant::now() + Duration::from_secs(5);
    while !reader.is_finished() && Instant::now() < until { thread::sleep(Duration::from_millis(5)); }
    if !reader.is_finished() { return Err(FixtureError::Thread); }
    reader.join().map_err(|_| FixtureError::Thread)??;
    Ok(())
}
