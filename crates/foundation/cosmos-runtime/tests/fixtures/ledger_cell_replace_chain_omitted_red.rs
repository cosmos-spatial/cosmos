#![forbid(unsafe_code)]

//! 隔离 RED：错误费用替身遗漏 Cell.set → Cell.replace → mem.replace 子链。
//!
//! 以下类型只在本 fixture 中对应账目形状；它们不是生产私有布局的证据。
//! 所有实际值均完整初始化，尺寸由类型取得，不读取未初始化存储。正式 GREEN
//! 必须在所属生产模块中使用真实私有类型另作独立参考。

use core::cell::{Cell, UnsafeCell};
use core::mem::size_of;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FixtureLedgerState {
    Open,
    Sealed,
    ClosedWithResult,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct FixtureBook {
    state: FixtureLedgerState,
    borrowed: u64,
    exit: u64,
    used: u64,
    pending: u64,
    reserved: u64,
    high_water: u64,
    limit: u64,
}

struct FixtureLedger {
    book: Cell<FixtureBook>,
}

#[derive(Clone, Copy)]
#[repr(u32)]
enum FixtureErrorCode {
    InternalInvariantViolation = 9,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
#[repr(u32)]
enum FixtureErrorStage {
    ResourceAdmission = 2,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct FixtureError {
    code: FixtureErrorCode,
    stage: Option<FixtureErrorStage>,
    input_index: Option<u64>,
}

struct CandidateCost {
    cell_set: u64,
    seal: u64,
}

struct CompleteLowerBound {
    cell_set: u128,
    seal: u128,
}

fn size<T>() -> Option<u64> {
    u64::try_from(size_of::<T>()).ok()
}

fn sum(parts: &[u64]) -> Option<u64> {
    parts.iter().copied().try_fold(0_u64, u64::checked_add)
}

/// 计算故意遗漏 replace 子链的错误候选，只保留 set 自身完整帧。
///
/// 所有尺寸换算与求和受检，失败返回 None；唯一目标错误是把 Cell.set
/// 当作叶子，不计 Cell.replace 和 mem.replace。seal 父帧和 get/error
/// 子链仍完整保留，以排除用父层遗漏或裸返回载荷制造失败。时间和额外
/// 空间均为 O(1)，无分配、外借、资源清理或共享可变状态。
fn cost_omitting_replace_chain() -> Option<CandidateCost> {
    let cell_set = sum(&[
        size::<&Cell<FixtureBook>>()?,
        size::<FixtureBook>()?,
        size::<FixtureBook>()?, // set 丢弃的完整 replace 返回值。
        size::<()>()?,
    ])?;
    let unsafe_cell_get = sum(&[
        size::<&UnsafeCell<FixtureBook>>()?,
        size::<*const UnsafeCell<FixtureBook>>()?,
        size::<*const FixtureBook>()?,
        size::<*mut FixtureBook>()?,
    ])?;
    let cell_get = sum(&[
        size::<&Cell<FixtureBook>>()?,
        size::<*mut FixtureBook>()?,
        size::<FixtureBook>()?,
        unsafe_cell_get,
    ])?;
    let error_new = sum(&[size::<FixtureErrorCode>()?, size::<FixtureError>()?])?;
    let seal_frame = sum(&[
        size::<&FixtureLedger>()?,
        size::<FixtureBook>()?,
        size::<FixtureLedgerState>()?,
        size::<FixtureLedgerState>()?,
        size::<bool>()?,
        size::<bool>()?,
        size::<bool>()?,
        size::<bool>()?,
        size::<bool>()?,
        size::<Result<(), FixtureError>>()?,
        size::<FixtureError>()?,
    ])?;
    let seal = seal_frame.checked_add(cell_get.max(error_new).max(cell_set))?;
    Some(CandidateCost { cell_set, seal })
}

/// 独立按完整显式参数、保留槽、返回和直接子链形成 u128 下界。
///
/// 本参考不调用错误候选的尺寸/求和辅助，也不依赖最终聚合最大值。
/// read_via_copy/write_via_move 是任务合同具名标准原语的终点；显式值
/// 仍在下式中完整加算。当前固定局部类型的尺寸在 u128 中精确求和，
/// 本 fixture 以 overflow-checks=yes 编译；时间和额外空间均为 O(1)。
fn complete_chain_lower_bound() -> CompleteLowerBound {
    let book = size_of::<FixtureBook>() as u128;
    let state = size_of::<FixtureLedgerState>() as u128;
    let boolean = size_of::<bool>() as u128;
    let unit = size_of::<()>() as u128;
    let cell_ref = size_of::<&Cell<FixtureBook>>() as u128;
    let unsafe_cell_ref = size_of::<&UnsafeCell<FixtureBook>>() as u128;
    let unsafe_cell_const_ptr = size_of::<*const UnsafeCell<FixtureBook>>() as u128;
    let book_const_ptr = size_of::<*const FixtureBook>() as u128;
    let book_mut_ptr = size_of::<*mut FixtureBook>() as u128;
    let book_mut_ref = size_of::<&mut FixtureBook>() as u128;

    let read_via_copy = book_const_ptr + book;
    let write_via_move = book_mut_ptr + book + unit;
    let mem_replace_frame = book_mut_ref + book + book + book_const_ptr + book_mut_ptr + book;
    let mem_replace = mem_replace_frame + read_via_copy.max(write_via_move);
    let unsafe_cell_get = unsafe_cell_ref + unsafe_cell_const_ptr + book_const_ptr + book_mut_ptr;
    let cell_replace_frame = cell_ref + book + book_mut_ptr + book_mut_ref + book;
    let cell_replace = cell_replace_frame + unsafe_cell_get.max(mem_replace);
    let cell_set_frame = cell_ref + book + book + unit;
    let cell_set = cell_set_frame + cell_replace;

    let cell_get = cell_ref + book_mut_ptr + book + unsafe_cell_get;
    let error_new = size_of::<FixtureErrorCode>() as u128 + size_of::<FixtureError>() as u128;
    let seal_frame = size_of::<&FixtureLedger>() as u128
        + book
        + 2 * state
        + 5 * boolean
        + size_of::<Result<(), FixtureError>>() as u128
        + size_of::<FixtureError>() as u128;
    let seal = seal_frame + cell_get.max(error_new).max(cell_set);
    CompleteLowerBound { cell_set, seal }
}

#[test]
fn complete_cell_set_and_seal_chains_must_be_covered() {
    let ledger = FixtureLedger {
        book: Cell::new(FixtureBook {
            state: FixtureLedgerState::Open,
            borrowed: 8,
            exit: 16,
            used: 16,
            pending: 0,
            reserved: 24,
            high_water: 24,
            limit: 24,
        }),
    };
    let initialized_error = FixtureError {
        code: FixtureErrorCode::InternalInvariantViolation,
        stage: None,
        input_index: None,
    };
    let initialized_result: Result<(), FixtureError> = Err(initialized_error);
    assert!(initialized_result.is_err());
    let mut book = ledger.book.get();
    book.state = FixtureLedgerState::Sealed;
    ledger.book.set(book);
    assert_eq!(ledger.book.get().state, FixtureLedgerState::Sealed);

    let candidate = cost_omitting_replace_chain().expect("固定局部尺寸必须可表示");
    let lower_bound = complete_chain_lower_bound();
    let covers_cell_set = u128::from(candidate.cell_set) >= lower_bound.cell_set;
    let covers_seal = u128::from(candidate.seal) >= lower_bound.seal;

    // 两个具名链分别比较，不能由全入口 max 的其他主导项代替此义务。
    assert!(
        covers_cell_set && covers_seal,
        "错误候选遗漏 Cell.set→Cell.replace→mem.replace；C_Cell_set不足={}，候选={}，完整链下界={}；C_seal不足={}，候选={}，完整链下界={}",
        !covers_cell_set,
        candidate.cell_set,
        lower_bound.cell_set,
        !covers_seal,
        candidate.seal,
        lower_bound.seal,
    );
}
