//! 比较/平方工作owner串行真实释放，纯读取D=0不外推至算术。
use cosmos_foundation::{CancellationToken,Result,checked::{checked_add,checked_usize_to_u64}};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalCapacity,RationalRef,SquareClassification,compare_rational,classify_rational_square,common::observe,
    rational_workspace::split_rational_outputs,contract::numeric_partitions::split_square_scratch};
pub(super) fn comparison_workspace_layout(left:&NaturalCapacity,right:&NaturalCapacity)->Result<BufferLayout<u32>> {
    let a=left.limb_capacity();let b=right.limb_capacity();let a=checked!(checked_usize_to_u64(a));let b=checked!(checked_usize_to_u64(b));let total=checked!(checked_add(a,b));let layout=take!(BufferLayout::for_capacity(total));Ok(layout)
}
pub(super) fn square_workspace_layout(root:&NaturalCapacity,remainder:&NaturalCapacity,threshold:&NaturalCapacity)->Result<BufferLayout<u32>> {
    let a=root.limb_capacity();let b=remainder.limb_capacity();let c=threshold.limb_capacity();
    let a=checked!(checked_usize_to_u64(a));let b=checked!(checked_usize_to_u64(b));let c=checked!(checked_usize_to_u64(c));
    let ab=checked!(checked_add(a,b));let total=checked!(checked_add(ab,c));let layout=take!(BufferLayout::for_capacity(total));Ok(layout)
}
pub(super) fn compare_owned_value(input:&RationalRef<'_,'_>,left:&NaturalCapacity,right:&NaturalCapacity,layout:BufferLayout<u32>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<core::cmp::Ordering> {
    take!(observe(token));let layout_ref=&layout;let count=layout_ref.capacity();let mut owner=take!(BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout));let owner_ref=&mut owner;let mut loan=owner_ref.loan();
    let loan_ref=&mut loan;take!(loan_ref.fill_to(count,u32::MAX,token));let loan_ref=&mut loan;let packed=loan_ref.as_mut_slice();
    let pair=take!(split_rational_outputs(&mut *packed,left,right));let (a,b)=pair;let left_input=input;let right_input=input;
    let result=take!(compare_rational(left_input,right_input,&mut *a,&mut *b,left,right,token));drop(loan);drop(owner);Ok(result)
}
pub(super) fn square_owned_value(input:&RationalRef<'_,'_>,root:&NaturalCapacity,remainder:&NaturalCapacity,threshold:&NaturalCapacity,layout:BufferLayout<u32>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<SquareClassification> {
    take!(observe(token));let layout_ref=&layout;let count=layout_ref.capacity();let mut owner=take!(BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout));let owner_ref=&mut owner;let mut loan=owner_ref.loan();
    let loan_ref=&mut loan;take!(loan_ref.fill_to(count,u32::MAX,token));let loan_ref=&mut loan;let packed=loan_ref.as_mut_slice();
    let parts=take!(split_square_scratch(&mut *packed,root,remainder,threshold));let (s,r,c)=parts;
    let result=take!(classify_rational_square(input,&mut *s,&mut *r,&mut *c,root,remainder,threshold,token));drop(loan);drop(owner);Ok(result)
}
