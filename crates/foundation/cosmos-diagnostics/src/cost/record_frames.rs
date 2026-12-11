//! 实际源码对象H；保守分支绑定合计，不依赖内联或分支存储合并。
//!
//! 各项包含参数、具名/匹配槽及完整返回。F/bool保留还覆盖传播分类与
//! 分支判别临时值；绝不以payload替代Result。所有数组只在const求值中。

use crate::{facts::*, FormationFailure as F, RecordKind, FormOutcome, ReportOutcome, StderrOutcome,
    record::storage::{Cursor, Line, EnumText}, ucrt::api::{Backend, Ucrt}};
use cosmos_foundation::{ErrorCode, ErrorStage};
use super::arithmetic::{frame, size as s};

type U = usize;
type S = &'static [u8];
type M = &'static mut [u8];
type C = Cursor<'static>;
type L = Line;
type T = EnumText;
type R = Result<(), F>;
type R8 = Result<u8, F>;
type RB = Result<bool, F>;
type RK = Result<RecordKind, F>;
type FO = FormOutcome<'static>;
type RO = ReportOutcome;

/// S/U参数；Option<&u8>与匹配复制u8；失败分类；完整R8返回.
pub(crate) const fn read_byte() -> Option<u64> {
    frame(&[
        (1, s::<S>()), (1, s::<U>()), (1, s::<Option<&u8>>()),
        (1, s::<u8>()), (1, s::<F>()), (1, s::<R8>()),
    ], &[])
}

/// M/U/u8参数；可写重借用、完整Option、匹配槽与失败分类；R返回.
pub(crate) const fn write_byte() -> Option<u64> {
    frame(&[
        (2, s::<M>()), (1, s::<U>()), (1, s::<u8>()),
        (1, s::<Option<&mut u8>>()), (1, s::<&mut u8>()), (1, s::<F>()),
        (1, s::<R>()),
    ], &[])
}

/// 六具名U加Some(end)绑定；三具名bool加复合判断中间值；两个u8槽.
pub(crate) const fn append_bytes() -> Option<u64> {
    frame(&[
        (2, s::<M>()), (1, s::<&mut U>()), (1, s::<U>()),
        (1, s::<S>()), (7, s::<U>()), (4, s::<bool>()),
        (1, s::<Option<U>>()), (1, s::<R8>()), (2, s::<u8>()),
        (2, s::<R>()), (1, s::<F>()),
    ], &[])
}

/// 行/文本参数；数组切片、used引用、step及完整返回.
pub(crate) const fn line_append() -> Option<u64> {
    frame(&[
        (1, s::<&mut L>()), (1, s::<S>()), (1, s::<M>()),
        (1, s::<&mut U>()), (2, s::<R>()), (1, s::<F>()),
    ], &[])
}

/// digits本体；写/读视图；next匹配绑定额外U、prefix匹配绑定额外S.
pub(crate) const fn line_decimal() -> Option<u64> {
    frame(&[
        (1, s::<&mut L>()), (1, s::<u64>()), (1, s::<[u8;20]>()),
        (1, s::<M>()), (1, s::<u64>()), (1, s::<u8>()),
        (3, s::<U>()), (1, s::<bool>()), (1, s::<Option<U>>()),
        (2, s::<R>()), (1, s::<core::ops::Range<U>>()), (3, s::<S>()),
        (1, s::<Option<S>>()), (1, s::<F>()),
    ], &[])
}

/// 完整参数、复用step、Some(value)匹配u64及完整返回.
pub(crate) const fn append_enum_value() -> Option<u64> {
    frame(&[
        (1, s::<&mut L>()), (1, s::<T>()), (1, s::<bool>()),
        (1, s::<Option<u64>>()), (2, s::<R>()), (1, s::<u64>()),
        (1, s::<F>()),
    ], &[])
}

/// 完整参数及复用step/传播分类/完整R返回.
pub(crate) const fn line_enum() -> Option<u64> {
    frame(&[
        (1, s::<&mut L>()), (1, s::<S>()), (1, s::<T>()),
        (1, s::<bool>()), (1, s::<Option<u64>>()), (2, s::<R>()),
        (1, s::<F>()),
    ], &[])
}

/// 行/标签/文本参数及复用step和完整返回.
pub(crate) const fn line_text() -> Option<u64> {
    frame(&[
        (1, s::<&mut L>()), (2, s::<S>()), (2, s::<R>()),
        (1, s::<F>()),
    ], &[])
}

/// 完整NF参数；Known绑定u64、missing文本、step和完整返回.
pub(crate) const fn line_number() -> Option<u64> {
    frame(&[
        (1, s::<&mut L>()), (1, s::<S>()), (1, s::<NumberFact>()),
        (1, s::<u64>()), (1, s::<S>()), (2, s::<R>()),
        (1, s::<F>()),
    ], &[])
}

/// 原阶段Option、Some绑定阶段、text/code/missing和step均保留.
pub(crate) const fn line_stage() -> Option<u64> {
    frame(&[
        (1, s::<&mut L>()), (1, s::<S>()), (1, s::<&ErrorFacts>()),
        (1, s::<bool>()), (1, s::<Option<ErrorStage>>()), (1, s::<ErrorStage>()),
        (1, s::<T>()), (1, s::<Option<u64>>()), (1, s::<S>()),
        (2, s::<R>()), (1, s::<F>()),
    ], &[])
}

/// 原索引Option、Some绑定u64、完整NF、step及返回.
pub(crate) const fn line_index() -> Option<u64> {
    frame(&[
        (1, s::<&mut L>()), (1, s::<S>()), (1, s::<&ErrorFacts>()),
        (1, s::<Option<u64>>()), (1, s::<u64>()), (1, s::<NumberFact>()),
        (2, s::<R>()), (1, s::<F>()),
    ], &[])
}

/// 有符号参数、符号分支及扩宽求负所用的值、完整子返回和传播分类。
pub(crate) const fn append_signed_decimal() -> Option<u64> {
    frame(&[(1, s::<&mut L>()), (1, s::<i64>()), (1, s::<bool>()),
        (2, s::<i128>()), (1, s::<u64>()), (2, s::<R>()), (1, s::<F>())], &[])
}

/// 标签和有符号值与逐次形成的结果槽；复用同一行。
pub(crate) const fn line_signed_number() -> Option<u64> {
    frame(&[(1, s::<&mut L>()), (1, s::<S>()), (1, s::<i64>()),
        (2, s::<R>()), (1, s::<F>())], &[])
}

/// text/code；OR模式共用index引用及复制值；复用step与完整返回.
pub(crate) const fn line_position() -> Option<u64> {
    frame(&[
        (1, s::<&mut L>()), (1, s::<&Position>()), (1, s::<bool>()),
        (1, s::<T>()), (1, s::<Option<u64>>()), (1, s::<&u64>()),
        (1, s::<u64>()), (1, s::<&i64>()), (1, s::<i64>()),
        (2, s::<R>()), (1, s::<F>()),
    ], &[])
}

/// 读视图、Some(prefix)匹配引用及外层prefix分别计三个S.
pub(crate) const fn append_required() -> Option<u64> {
    frame(&[
        (1, s::<&mut C>()), (1, s::<&L>()), (1, s::<core::ops::RangeTo<U>>()),
        (3, s::<S>()), (1, s::<Option<S>>()), (1, s::<M>()),
        (1, s::<&mut U>()), (2, s::<R>()), (1, s::<F>()),
    ], &[])
}

/// checked、Some(end)绑定及外层end两U、fits、step与完整RB返回.
pub(crate) const fn append_optional() -> Option<u64> {
    frame(&[
        (1, s::<&mut C>()), (1, s::<&L>()), (1, s::<Option<U>>()),
        (2, s::<U>()), (1, s::<bool>()), (1, s::<R>()),
        (1, s::<F>()), (1, s::<RB>()),
    ], &[])
}

/// 输出/长度重借用及step完整保留.
pub(crate) const fn append_tail() -> Option<u64> {
    frame(&[
        (1, s::<&mut C>()), (1, s::<S>()), (1, s::<M>()),
        (1, s::<&mut U>()), (2, s::<R>()), (1, s::<F>()),
    ], &[])
}

/// formed完整R、row只读引用、step完整RB及完整返回.
pub(crate) const fn optional_enum() -> Option<u64> {
    frame(&[
        (1, s::<&mut C>()), (1, s::<&mut L>()), (1, s::<S>()),
        (1, s::<T>()), (1, s::<R>()), (1, s::<&L>()),
        (2, s::<RB>()), (1, s::<F>()),
    ], &[])
}

/// formed完整R、row只读引用、step完整RB及完整返回.
pub(crate) const fn optional_number() -> Option<u64> {
    frame(&[
        (1, s::<&mut C>()), (1, s::<&mut L>()), (1, s::<S>()),
        (1, s::<NumberFact>()), (1, s::<R>()), (1, s::<&L>()),
        (2, s::<RB>()), (1, s::<F>()),
    ], &[])
}

/// original/cleanup/清理Error/position/row引用，复用text/module/step及返回.
pub(crate) const fn form_core() -> Option<u64> {
    frame(&[
        (1, s::<&TerminalFailureFacts>()), (1, s::<&mut C>()), (1, s::<&mut L>()),
        (1, s::<bool>()), (2, s::<&ErrorFacts>()), (1, s::<&Cleanup>()),
        (1, s::<&Position>()), (1, s::<&L>()), (1, s::<T>()),
        (1, s::<S>()), (2, s::<R>()), (1, s::<F>()),
    ], &[])
}

/// 两溢出u64引用；九NF引用及其九Known匹配引用；复制载荷保守逐次计.
pub(crate) const fn form_trigger() -> Option<u64> {
    frame(&[
        (1, s::<&Trigger>()), (1, s::<&mut C>()), (1, s::<&mut L>()),
        (1, s::<T>()), (12, s::<&u64>()), (9, s::<&NumberFact>()),
        (12, s::<u64>()), (2, s::<&i64>()), (2, s::<i64>()),
        (1, s::<NumberFact>()), (2, s::<RB>()), (1, s::<R>()),
        (1, s::<bool>()), (1, s::<F>()),
    ], &[])
}

/// 37NF/四分类匹配引用、四完整分类局部和复用NF/step；无完整Input复制.
pub(crate) const fn form_input() -> Option<u64> {
    frame(&[
        (1, s::<&Input>()), (1, s::<&mut C>()), (1, s::<&mut L>()),
        (1, s::<T>()), (37, s::<&NumberFact>()), (1, s::<&PropertyDomain>()),
        (1, s::<&PropertyCoverage>()), (1, s::<&GraphOriginCarrier>()), (1, s::<&GraphReferenceKind>()),
        (1, s::<PropertyDomain>()), (1, s::<PropertyCoverage>()), (1, s::<GraphOriginCarrier>()),
        (1, s::<GraphReferenceKind>()), (1, s::<NumberFact>()), (2, s::<RB>()),
        (1, s::<bool>()), (1, s::<F>()),
    ], &[])
}

/// 14u64/13NF匹配引用；Observed两臂各有完整状态/时点局部，分别计两份.
pub(crate) const fn form_resource() -> Option<u64> {
    frame(&[
        (1, s::<&Resource>()), (1, s::<&mut C>()), (1, s::<&mut L>()),
        (1, s::<T>()), (14, s::<&u64>()), (13, s::<&NumberFact>()),
        (2, s::<&LedgerStateFact>()), (2, s::<&SnapshotMoment>()), (2, s::<LedgerStateFact>()),
        (2, s::<SnapshotMoment>()), (1, s::<u64>()), (1, s::<NumberFact>()),
        (2, s::<RB>()), (1, s::<bool>()), (1, s::<F>()),
    ], &[])
}

/// 完整按值分类、text、step与RB返回.
pub(crate) const fn form_publication() -> Option<u64> {
    frame(&[
        (1, s::<Publication>()), (1, s::<&mut C>()), (1, s::<&mut L>()),
        (1, s::<T>()), (2, s::<RB>()), (1, s::<bool>()),
        (1, s::<F>()),
    ], &[])
}

/// 参数引用、Known匹配引用、复制u64和完整NF返回.
pub(crate) const fn copy_number_fact() -> Option<u64> {
    frame(&[
        (1, s::<&NumberFact>()), (1, s::<&u64>()), (1, s::<u64>()),
        (1, s::<NumberFact>()),
    ], &[])
}

/// capacity参数；checked/body_limit及Some(limit)；四Ok绑定加kept/truncated六bool；七Err绑定.
pub(crate) const fn form_detailed() -> Option<u64> {
    frame(&[
        (1, s::<&TerminalFailureFacts>()), (1, s::<&mut C>()), (1, s::<&mut L>()),
        (1, s::<U>()), (1, s::<Option<U>>()), (2, s::<U>()),
        (1, s::<R>()), (1, s::<RB>()), (6, s::<bool>()),
        (1, s::<RecordKind>()), (1, s::<&Trigger>()), (1, s::<&Input>()),
        (1, s::<&Resource>()), (1, s::<Publication>()), (7, s::<F>()),
        (1, s::<RK>()),
    ], &[])
}

/// capacity参数；checked/body_limit及Some(limit)；复用step和完整R返回.
pub(crate) const fn form_simplified() -> Option<u64> {
    frame(&[
        (1, s::<&TerminalFailureFacts>()), (1, s::<&mut C>()), (1, s::<&mut L>()),
        (1, s::<U>()), (1, s::<Option<U>>()), (2, s::<U>()),
        (2, s::<R>()), (1, s::<F>()),
    ], &[])
}

/// cleanup/清理Error引用、original_code/cleanup_code两完整ErrorCode槽，
/// cancelled/cleanup_failed两个bool及完整bool返回；显式match没有派生比较子链。
pub(crate) const fn is_normal_cancellation() -> Option<u64> {
    frame(&[
        (1, s::<&TerminalFailureFacts>()), (1, s::<&Cleanup>()), (1, s::<&ErrorFacts>()),
        (2, s::<ErrorCode>()), (3, s::<bool>()),
    ], &[])
}

/// 长度/容量/used；C/L及独占引用；RK/两失败/R；成功绑定kind及最终kind两份.
pub(crate) const fn form_selected() -> Option<u64> {
    frame(&[
        (1, s::<&TerminalFailureFacts>()), (2, s::<M>()), (3, s::<U>()),
        (1, s::<bool>()), (1, s::<C>()), (1, s::<L>()),
        (1, s::<&mut C>()), (1, s::<&mut L>()), (1, s::<RK>()),
        (2, s::<F>()), (1, s::<R>()), (2, s::<RecordKind>()),
        (2, s::<S>()), (1, s::<FO>()),
    ], &[])
}

/// S/U参数、RangeTo索引值与完整S返回；失败冷链由不变量排除.
pub(crate) const fn valid_prefix() -> Option<u64> {
    frame(&[
        (2, s::<S>()), (1, s::<U>()), (1, s::<core::ops::RangeTo<U>>()),
    ], &[])
}

/// 事实/输出引用、取消bool、局部FO和完整FO返回.
pub(crate) const fn form_failure_record() -> Option<u64> {
    frame(&[
        (1, s::<&TerminalFailureFacts>()), (1, s::<M>()), (1, s::<bool>()),
        (2, s::<FO>()),
    ], &[])
}

/// 事实引用、Ucrt及可变引用、局部RO与完整返回.
pub(crate) const fn report_terminal_failure() -> Option<u64> {
    frame(&[
        (1, s::<&TerminalFailureFacts>()), (1, s::<Ucrt>()), (1, s::<&mut Ucrt>()),
        (2, s::<RO>()),
    ], &[])
}

/// Backend参数、取消bool、2048本体/切片、RO局部及完整返回。
pub(crate) const fn report_with<B: Backend>() -> Option<u64> {
    frame(&[(1, s::<&TerminalFailureFacts>()), (1, s::<&mut B>()), (1, s::<bool>()),
        (1, s::<[u8;2048]>()), (1, s::<M>()), (2, s::<RO>())], &[])
}

/// FO、成功bytes/kind/outcome及两失败绑定，完整RO返回。
pub(crate) const fn report_in_buffer_with<B: Backend>() -> Option<u64> {
    frame(&[(1, s::<&TerminalFailureFacts>()), (1, s::<M>()), (1, s::<&mut B>()),
        (1, s::<FO>()), (1, s::<S>()), (1, s::<RecordKind>()), (1, s::<StderrOutcome>()),
        (2, s::<F>()), (1, s::<RO>())], &[])
}
