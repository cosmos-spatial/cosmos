//! 使用既有固定替身验证真实存储编排；不替换形成函数或增加生产故障开关。

use cosmos_foundation::ErrorCode;
use crate::{facts::*, FormOutcome, ReportOutcome as R, RecordKind as K, StderrOutcome as O,
    form_failure_record, terminal::{report_in_buffer_with, report_with}};
use super::{record_facts::{maximum, minimal, error}, scripted::ScriptedBackend, call::Call};

#[test]
fn shared_record_terminal_same_buffer_simplifies_once() {
    let facts = maximum(Operation::RationalNormalize, false);
    let mut output = [0xA5; 702];
    let mut token = 0u8;
    let stream = (&raw mut token).cast();
    let mut backend = ScriptedBackend::new(stream, &output);
    // Safety：替身不解引用流身份；output初始化且独占，Backend仅同步比较预给
    // 地址/长度，errno由worker提供有效本地槽，不接入CRT或外部可写缓冲。
    let result = unsafe { report_in_buffer_with(&facts, &mut output, &mut backend) };
    assert_eq!(result, R::BackendFinished { kind: K::Simplified, outcome: O::WrittenAndFlushed });
    assert_eq!(backend.count, 8);
    assert!(!backend.abnormal && !backend.held);
    assert!(matches!(backend.calls[5], Call::Write { buffer: true, count: 702, .. }));
    assert!(core::str::from_utf8(&output).unwrap().contains("详细诊断: 不可用\n"));
    assert_eq!(facts.original.error.code, ErrorCode::RepresentationCapacityExceeded);
    let mut insufficient = [0xA5; 701];
    let mut unused = ScriptedBackend::new(stream, &insufficient);
    // Safety：同上，容量失败不会进入Backend。
    let result = unsafe { report_in_buffer_with(&facts, &mut insufficient, &mut unused) };
    assert!(matches!(result, R::NotFormed { .. }));
    assert_eq!(unused.count, 0);
}

#[test]
fn shared_record_terminal_failures_stop_after_one_backend() {
    let facts = minimal();
    let mut expected_buffer = [0u8; 2048];
    let expected = match form_failure_record(&facts, &mut expected_buffer) {
        FormOutcome::Formed { bytes, .. } => bytes.to_vec(),
        _ => panic!("准备形成失败"),
    };
    for (mode, written, flush, outcome, calls) in [
        (1, expected.len(), 0, O::ModeRejected, 1),
        (0, 0, 0, O::WriteNotComplete, 7),
        (0, expected.len(), 1, O::FlushFailed, 8),
    ] {
        let mut output = [0xA5; 2048];
        let mut token = 0u8;
        let mut backend = ScriptedBackend::new((&raw mut token).cast(), &output[..expected.len()]);
        backend.mode = mode;
        backend.written = written;
        backend.flush_status = flush;
        // Safety：固定替身、初始化独占缓冲及同线程同步调用，与上一用例相同。
        let result = unsafe { report_in_buffer_with(&facts, &mut output, &mut backend) };
        assert_eq!(result, R::BackendFinished { kind: K::Detailed, outcome });
        assert_eq!(backend.count, calls);
        assert!(!backend.abnormal && !backend.held);
        assert_eq!(&output[..expected.len()], expected.as_slice());
        assert_eq!(facts.original.error.code, ErrorCode::CandidateRejected);
    }
}

#[test]
fn shared_record_terminal_cancel_and_actual_cleanup_error() {
    let mut facts = minimal();
    facts.original.error.code = ErrorCode::Cancelled;
    let mut output = [0xA5; 2048];
    assert_eq!(form_failure_record(&facts, &mut output), FormOutcome::SuppressedCancellation);
    assert!(output.iter().all(|value| *value == 0xA5));
    let mut token = 0u8;
    let mut backend = ScriptedBackend::new((&raw mut token).cast(), &[]);
    // Safety：固定替身；正常取消在建立报告数组或进入Backend之前返回。
    assert_eq!(unsafe { report_with(&facts, &mut backend) }, R::SuppressedCancellation);
    assert_eq!(backend.count, 0);
    facts.cleanup = Cleanup::ErrorReturned(error(ErrorCode::Cancelled));
    // Safety：同上；取消清理仍是正常取消。
    assert_eq!(unsafe { report_with(&facts, &mut backend) }, R::SuppressedCancellation);
    assert_eq!(backend.count, 0);
    facts.cleanup = Cleanup::ErrorReturned(error(ErrorCode::AllocationFailed));
    let expected = match form_failure_record(&facts, &mut output) {
        FormOutcome::Formed { bytes, .. } => bytes.to_vec(),
        _ => panic!("实际清理错误不应被抑制"),
    };
    assert!(core::str::from_utf8(&expected).unwrap().contains("原因: 已响应外部取消 [ErrorCode::Cancelled=7]"));
    assert!(core::str::from_utf8(&expected).unwrap().contains("清理错误: 实际分配失败 [ErrorCode::AllocationFailed=6]"));
    let mut backend = ScriptedBackend::new((&raw mut token).cast(), &output[..expected.len()]);
    // Safety：固定替身，借用保活且指向预登记的同一初始化缓冲。
    let result = unsafe { report_in_buffer_with(&facts, &mut output, &mut backend) };
    assert_eq!(result, R::BackendFinished { kind: K::Detailed, outcome: O::WrittenAndFlushed });
    assert_eq!(backend.count, 8);
    assert!(!backend.abnormal && !backend.held);
    assert_eq!(facts.original.error.code, ErrorCode::Cancelled);
}
