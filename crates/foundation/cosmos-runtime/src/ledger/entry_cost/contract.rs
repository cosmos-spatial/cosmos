extern crate std;

use core::alloc::Layout;
use core::cell::{Cell, UnsafeCell};
use core::mem::{MaybeUninit, size_of};
use core::ptr::NonNull;

use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::{BufferElement, Building, LoanBuffer, OwnedBuffer};
use crate::{BudgetedBuffer, LedgerSnapshot, LedgerState, ResourceLedger};

use super::super::Book;
use super::{arithmetic, budgeted_loan, cell, compute, ledger_cost, resource_entry_control_cost,
    resource_entry_static_control_cost};

fn s<T>() -> u128 { size_of::<T>() as u128 }

#[test]
fn actual_private_cell_and_ledger_frames_match_independent_u128() {
    let b = s::<Book>();
    let cb = s::<Cell<Book>>();
    let ub = s::<UnsafeCell<Book>>();
    let cell_reference = s::<&Cell<Book>>();
    let pointer = s::<*mut Book>();
    let constant_pointer = s::<*const Book>();
    let destination = s::<&mut Book>();
    let z = s::<Error>();
    let u = s::<u64>();
    let option = s::<Option<u64>>();
    let result = s::<Result<u64>>();

    let unsafe_new = b + ub;
    let cell_new = b + ub + cb + unsafe_new;
    let unsafe_get = s::<&UnsafeCell<Book>>() + s::<*const UnsafeCell<Book>>() + constant_pointer + pointer;
    let cell_get = cell_reference + pointer + b + unsafe_get;
    let read = constant_pointer + b;
    let write = pointer + b + s::<()>();
    let replace = destination + b + b + constant_pointer + pointer + b + read.max(write);
    let cell_replace = cell_reference + b + pointer + destination + b + unsafe_get.max(replace);
    let cell_set = cell_reference + b + b + s::<()>() + cell_replace;

    // 各非主导子链也分别对照，不能只验证最终 max。
    assert_eq!(u128::from(cell::unsafe_new().unwrap()), unsafe_new);
    assert_eq!(u128::from(cell::cell_new().unwrap()), cell_new);
    assert_eq!(u128::from(cell::unsafe_get().unwrap()), unsafe_get);
    assert_eq!(u128::from(cell::cell_get().unwrap()), cell_get);
    assert_eq!(u128::from(cell::read_via_copy().unwrap()), read);
    assert_eq!(u128::from(cell::write_via_move().unwrap()), write);
    assert_eq!(u128::from(cell::mem_replace().unwrap()), replace);
    assert_eq!(u128::from(cell::cell_replace().unwrap()), cell_replace);
    assert_eq!(u128::from(cell::cell_set().unwrap()), cell_set);

    let error_new = s::<ErrorCode>() + z;
    let native_add = u + u + option;
    let base_add = u + u + option + native_add;
    let closure = s::<()>() + z + error_new;
    let ok_or_else = option + s::<()>() + result + z + u + z + closure;
    let new_frame = 4 * u + s::<Result<ResourceLedger>>() + z
        + u + option + result + 3 * s::<bool>() + s::<LedgerState>()
        + b + cb + s::<ResourceLedger>();
    let new = new_frame + base_add.max(ok_or_else).max(error_new).max(cell_new);
    let snapshot = s::<&ResourceLedger>() + b + s::<LedgerSnapshot>() + s::<LedgerSnapshot>() + cell_get;
    let seal_frame = s::<&ResourceLedger>() + s::<Result<()>>() + z
        + b + 2 * s::<LedgerState>() + 5 * s::<bool>();
    let seal = seal_frame + cell_get.max(error_new).max(cell_set);
    let query = option + u + result + z + error_new;

    assert_eq!(u128::from(ledger_cost::error_new().unwrap()), error_new);
    assert_eq!(u128::from(ledger_cost::native_add().unwrap()), native_add);
    assert_eq!(u128::from(ledger_cost::base_add().unwrap()), base_add);
    assert_eq!(u128::from(ledger_cost::error_closure().unwrap()), closure);
    assert_eq!(u128::from(ledger_cost::ok_or_else().unwrap()), ok_or_else);
    assert_eq!(u128::from(ledger_cost::new().unwrap()), new);
    assert_eq!(u128::from(ledger_cost::snapshot().unwrap()), snapshot);
    assert_eq!(u128::from(ledger_cost::seal().unwrap()), seal);
    assert_eq!(u128::from(super::query().unwrap()), query);
    std::println!("Runtime私有布局: Book={b} Cell={cb} UnsafeCell={ub} Error={z}; UnsafeCell.new={unsafe_new} Cell.new={cell_new} UnsafeCell.get={unsafe_get} Cell.get={cell_get} read={read} write={write} mem.replace={replace} Cell.replace={cell_replace} Cell.set={cell_set}");
    std::println!("Runtime账目链: Error.new={error_new} native.add={native_add} base.add={base_add} closure={closure} ok_or_else={ok_or_else} new={new} snapshot={snapshot} seal={seal} query={query}");
}

/// Raw 的实际私有类型在 Memory 的独立参考中核验；这里按 Sized 引用的一指针
/// 表示重建同一 Memory 链，避免把生产 Memory 费用查询用作 oracle 的来源。
fn independent_owned_loan<T: BufferElement>() -> u128 {
    let raw_reference = s::<&()>();
    let layout = s::<&Layout>() + s::<usize>();
    let capacity = raw_reference + 3 * s::<usize>() + layout.max(s::<usize>());
    let pointer = s::<NonNull<MaybeUninit<T>>>() + s::<*mut MaybeUninit<T>>();
    let parts = s::<*mut MaybeUninit<T>>() + s::<usize>() + s::<&mut [MaybeUninit<T>]>();
    let storage = raw_reference + s::<*mut MaybeUninit<T>>() + s::<usize>()
        + s::<&mut [MaybeUninit<T>]>() + pointer.max(capacity).max(parts);
    let loan = s::<&mut [MaybeUninit<T>]>() + s::<&mut usize>() + s::<LoanBuffer<'_, T>>();
    s::<&mut OwnedBuffer<T, Building>>() + s::<&mut [MaybeUninit<T>]>()
        + s::<&mut usize>() + s::<LoanBuffer<'_, T>>() + storage.max(loan)
}

fn check_element<T: BufferElement>() {
    let owned = independent_owned_loan::<T>();
    let loan = s::<&mut BudgetedBuffer<'_, T, Building>>() + s::<LoanBuffer<'_, T>>() + owned;
    // 账目/Cell 参考已逐帧核验；聚合在另一种 u128 表达中逐项形成。
    let b = s::<Book>();
    let z = s::<Error>();
    let error = s::<ErrorCode>() + z;
    let add = 4 * s::<u64>() + 2 * s::<Option<u64>>();
    let conversion = s::<Option<u64>>() + 2 * s::<()>() + s::<u64>()
        + 3 * z + s::<Result<u64>>() + error;
    let cell_new = 2 * b + 2 * s::<UnsafeCell<Book>>() + s::<Cell<Book>>();
    let new = 5 * s::<u64>() + s::<Result<ResourceLedger>>() + z
        + s::<Option<u64>>() + s::<Result<u64>>() + 3 * s::<bool>()
        + s::<LedgerState>() + b + s::<Cell<Book>>() + s::<ResourceLedger>()
        + add.max(conversion).max(error).max(cell_new);
    let unsafe_get = s::<&UnsafeCell<Book>>() + s::<*const UnsafeCell<Book>>()
        + s::<*const Book>() + s::<*mut Book>();
    let get = s::<&Cell<Book>>() + s::<*mut Book>() + b + unsafe_get;
    let snapshot = s::<&ResourceLedger>() + b + 2 * s::<LedgerSnapshot>() + get;
    let read = s::<*const Book>() + b;
    let write = s::<*mut Book>() + b + s::<()>();
    let replace = s::<&mut Book>() + 3 * b + s::<*const Book>() + s::<*mut Book>() + read.max(write);
    let cell_replace = s::<&Cell<Book>>() + 2 * b + s::<*mut Book>()
        + s::<&mut Book>() + unsafe_get.max(replace);
    let set = s::<&Cell<Book>>() + 2 * b + s::<()>() + cell_replace;
    let seal = s::<&ResourceLedger>() + b + 2 * s::<LedgerState>() + 5 * s::<bool>()
        + s::<Result<()>>() + z + get.max(error).max(set);
    let query_reference = s::<Option<u64>>() + s::<u64>() + s::<Result<u64>>() + z + error;
    let expected = [new, snapshot, seal, loan, query_reference].into_iter().max().unwrap();

    assert_eq!(u128::from(budgeted_loan::<T>().unwrap()), loan);
    assert_eq!(u128::from(compute::<T>().unwrap()), expected);
    assert_eq!(u128::from(resource_entry_control_cost::<T>().unwrap()), expected);
    let static_value = const { resource_entry_static_control_cost::<T>() };
    assert_eq!(static_value.map(u128::from), Some(expected));
    std::println!("Runtime {}: Owned.loan={owned} Budgeted.loan={loan} new={new} snapshot={snapshot} seal={seal} query={query_reference} C03E={expected}", core::any::type_name::<T>());
    std::println!("Runtime {}: RBF03F.static={static_value:?}", core::any::type_name::<T>());
}

#[test]
fn all_supported_elements_and_non_dominant_entry_chains_match_independent_u128() {
    check_element::<u8>();
    check_element::<u32>();
    check_element::<u64>();
}

#[test]
fn const_composition_rejects_overflow_and_unknown_before_maximum() {
    use arithmetic::{maximum, sum};
    assert_eq!(sum(&[(1, Some(u64::MAX)), (1, Some(1))]), None);
    assert_eq!(sum(&[(2, Some(u64::MAX))]), None);
    assert_eq!(sum(&[(0, None)]), None);
    assert_eq!(maximum(&[Some(u64::MAX), None]), None);
    assert_eq!(maximum(&[None, Some(u64::MAX)]), None);
    assert_eq!(maximum(&[Some(1), sum(&[(1, Some(u64::MAX)), (1, Some(1))])]), None);
    assert_eq!(sum(&[(1, Some(u64::MAX))]), Some(u64::MAX));
    assert_eq!(sum(&[(2, Some(u64::MAX / 2))]), Some(u64::MAX - 1));
    assert_eq!(maximum(&[Some(0), Some(u64::MAX)]), Some(u64::MAX));
}
