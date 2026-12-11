use cosmos_foundation::{Error,ErrorCode,Result};
use super::{range::BorrowedByteRange as Range,arithmetic::{sub64,add64}};
type Slot=Option<Range>;
/// 安全复制指定槽；越界为IIV，O(1)，不修改数组。
fn read_slot<const N:usize>(ranges:&[Slot;N],index:usize)->Result<Slot>{
    let view:&[Slot]=ranges;let found=view.get(index);
    match found{Some(cell)=>{let copied=*cell;Ok(copied)},None=>{let code=ErrorCode::InternalInvariantViolation;let error=Error::new(code);Err(error)}}
}
/// 安全写一个槽；O(1)，越界不写，不持有两个可变元素引用。
fn write_slot<const N:usize>(ranges:&mut[Slot;N],index:usize,value:Slot)->Result<()>{
    let view:&mut[Slot]=ranges;let found=view.get_mut(index);
    match found{Some(cell)=>{*cell=value;Ok(())},None=>{let code=ErrorCode::InternalInvariantViolation;let error=Error::new(code);Err(error)}}
}
/// 排序前完整验证全部非空槽；倒置立即IIV且数组未改。O(N)/O(1)，无申请。
fn validate_ranges<const N:usize>(ranges:&[Slot;N])->Result<()>{
    let mut i=0;
    while i<N{
        let slot_result=read_slot(ranges,i);
        match slot_result{Err(error_read)=>return Err(error_read),Ok(slot)=>{
            match slot{None=>{},Some(range)=>{let first=range.first;let last=range.last;let inverted=first>last;
                if inverted{let code=ErrorCode::InternalInvariantViolation;let error_invalid=Error::new(code);return Err(error_invalid);}}}
            i+=1;
        }}
    }Ok(())
}
/// Some先于None，非空按起点稳定排序；O(1)，前件为全部范围已验证。
fn precedes(left:Slot,right:Slot)->bool{
    match left{None=>false,Some(left_range)=>match right{None=>true,Some(right_range)=>{let left_first=left_range.first;let right_first=right_range.first;left_first<right_first}}}
}
/// 固定有界插入排序；前件为全部范围通过验证。每轮前缀有序且多重集保持。
/// N由具名2/18槽消费者固定；j>0后才j-1，索引仍受检。O(N²)/O(1)，无分配/回调/并发写。
fn sort_ranges<const N:usize>(ranges:&mut[Slot;N])->Result<()>{
    let mut i=1;
    while i<N{
        let source_ref:&[Slot;N]=&*ranges;let candidate_result=read_slot(source_ref,i);
        match candidate_result{Err(error_candidate)=>return Err(error_candidate),Ok(candidate)=>{
            let mut j=i;
            while j>0{
                let previous_index=j-1;let previous_ref:&[Slot;N]=&*ranges;let previous_result=read_slot(previous_ref,previous_index);
                match previous_result{Err(error_previous)=>return Err(error_previous),Ok(previous)=>{
                    let move_previous=precedes(candidate,previous);
                    if move_previous{let shift_ref:&mut[Slot;N]=&mut*ranges;let shift_result=write_slot(shift_ref,j,previous);
                        match shift_result{Err(error_shift)=>return Err(error_shift),Ok(())=>{j=previous_index;}}}
                    else{break;}
                }}
            }
            let destination_ref:&mut[Slot;N]=&mut*ranges;let place_result=write_slot(destination_ref,j,candidate);
            match place_result{Err(error_place)=>return Err(error_place),Ok(())=>{i+=1;}}
        }}
    }Ok(())
}
/// 已验证闭区间精确长度；整u64域不可表示会失败，MAX单字节成功；O(1)。
fn range_length(range:Range)->Result<u64>{
    let first=range.first;let last=range.last;let difference_result=sub64(last,first);
    match difference_result{Err(error_difference)=>Err(error_difference),Ok(difference)=>add64(difference,1)}
}
/// 已验证且已排序输入的精确并集。total只含已关闭互斥段，active为最后未计段。
/// 仅交叠时延长末端，不算last+1判断邻接；所有长度/累计受检。O(N)/O(1)。
fn measure_sorted<const N:usize>(ranges:&[Slot;N])->Result<u64>{
    let mut i=0;let mut total=0;let mut active:Slot=None;
    while i<N{
        let slot_result=read_slot(ranges,i);
        match slot_result{Err(error_read)=>return Err(error_read),Ok(slot)=>{
            match slot{None=>break,Some(next)=>match active{None=>active=Some(next),Some(mut current)=>{
                let overlaps=next.first<=current.last;
                if overlaps{let extends=next.last>current.last;if extends{current.last=next.last;}active=Some(current);}
                else{let length_result=range_length(current);
                    match length_result{Err(error_length)=>return Err(error_length),Ok(length)=>{
                        let sum_result=add64(total,length);
                        match sum_result{Err(error_sum)=>return Err(error_sum),Ok(sum)=>{total=sum;active=Some(next);}}
                    }}
                }
            }}}
            i+=1;
        }}
    }
    match active{None=>Ok(total),Some(last)=>{let last_length_result=range_length(last);
        match last_length_result{Err(error_last_length)=>Err(error_last_length),Ok(last_length)=>add64(total,last_length)}}}
}
/// 完整入口先验证再排序合计；任一倒置失败不写数组，之后保持精确并集。
/// N固定2或18，O(N²)/O(1)辅助，数组归调用者；无申请/地址解引用/并发共享。
fn union_fixed<const N:usize>(ranges:&mut[Slot;N])->Result<u64>{
    let validation_ref:&[Slot;N]=&*ranges;let validation_result=validate_ranges(validation_ref);
    match validation_result{Err(error_validation)=>Err(error_validation),Ok(())=>{
        let sorting_ref:&mut[Slot;N]=&mut*ranges;let sorting_result=sort_ranges(sorting_ref);
        match sorting_result{Err(error_sorting)=>Err(error_sorting),Ok(())=>{let measurement_ref:&[Slot;N]=&*ranges;measure_sorted(measurement_ref)}}
    }}
}
/// 树两槽完整并集；None为空，错误不冒充部分B；O(1)，私有数组可排序。
pub(crate) fn union_two(ranges:&mut[Slot;2])->Result<u64>{union_fixed(ranges)}
/// 图十八槽完整并集；验证覆盖最后槽，未知/溢出不返回部分B；O(1)，无申请。
pub(crate) fn union_eighteen(ranges:&mut[Slot;18])->Result<u64>{union_fixed(ranges)}

#[cfg(test)]
#[path="contract.rs"]
mod contract;

#[cfg(test)]
#[path="graph_contract.rs"]
mod graph_contract;
