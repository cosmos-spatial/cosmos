//! 独立u128逐槽参考，不从生产帧生成期望值；合成故障实际执行同一const聚合。

extern crate std;

use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_add;
use cosmos_graph_schema::{SourceTreeLayout as L, source_tree_schema_control_cost};
use cosmos_index::U64KeySource;
use cosmos_memory::LoanBuffer;
use crate::{directed_topology_producer_control_cost, source_tree_producer_control_cost};
use super::{frames as h, arithmetic::sum, parent::complete_parent};

struct Kind;
type Src = U64KeySource<'static,Kind>;
fn s<T>() -> u128 { size_of::<T>() as u128 }

#[test]
fn independent_u128_five_complete_frames_and_both_real_child_queries() {
    let build_parameters = s::<&Src>()+s::<&mut LoanBuffer<'_,u64>>()+s::<CancellationToken<'_>>();
    let build_plan = s::<Result<()>>()+s::<u64>()+s::<Result<L>>()+s::<L>()
        +s::<usize>()+s::<usize>()+s::<usize>()+s::<bool>();
    let build = build_parameters+build_plan+s::<Error>()+s::<Result<()>>();
    let loop_parameters = 2*s::<usize>()+s::<&mut LoanBuffer<'_,u64>>()+s::<CancellationToken<'_>>();
    let emit_loop = loop_parameters+s::<Result<bool>>()+s::<bool>()+s::<Error>()+s::<Result<()>>();
    let step_parameters = 2*s::<usize>()+s::<&mut LoanBuffer<'_,u64>>()+s::<CancellationToken<'_>>();
    let step_progress = s::<Result<()>>()+s::<usize>()+s::<bool>()+s::<usize>()
        +s::<bool>()+s::<usize>()+s::<usize>()+s::<bool>();
    let step_append = s::<Result<u64>>()+s::<u64>()+s::<Result<()>>()+s::<bool>();
    let emit_step = step_parameters+step_progress+step_append+s::<Error>()+s::<Result<bool>>();
    let word_parameters = 2*s::<usize>();
    let word_locals = s::<bool>()+s::<usize>()+s::<bool>()+s::<usize>()+s::<bool>()+2*s::<usize>();
    let word = word_parameters+word_locals+s::<Error>()+s::<Result<u64>>();
    let query = s::<Error>()+s::<Result<u64>>()+s::<u64>()+s::<u64>()+s::<Option<u64>>()
        +s::<u64>()+s::<bool>()+s::<u64>()+s::<Error>()+s::<Result<u64>>();
    let expected = [build,emit_loop,emit_step,word,query];
    let actual = [h::build::<Kind>(),h::emit_loop(),h::emit_step(),h::word(),h::query()];
    for (index,(actual,expected)) in actual.into_iter().zip(expected).enumerate() {
        assert_eq!(actual.map(u128::from),Some(expected),"五个完整H[{index}]");
    }
    let parent = build+emit_loop+emit_step+word+query;
    assert_eq!(complete_parent::<Kind>().map(u128::from),Some(parent));
    let schema = source_tree_schema_control_cost::<Kind>().unwrap();
    let csr = directed_topology_producer_control_cost().unwrap();
    let child = u128::from(schema).max(u128::from(csr));
    assert_eq!(u128::from(source_tree_producer_control_cost::<Kind>().unwrap()),parent+child);
    std::println!("07B五H={expected:?}; A07B={parent}; C07A={schema}; C06B={csr}; C07B={}",parent+child);
}

#[test]
fn actual_const_parent_sum_unknown_zero_times_unknown_and_overflow() {
    const UNKNOWN: Option<u64> = sum(&[(1,h::build::<Kind>()),(1,h::emit_loop()),
        (1,h::emit_step()),(1,None),(1,h::query())]);
    const ZERO_UNKNOWN: Option<u64> = sum(&[(0,None)]);
    const PRODUCT_OVERFLOW: Option<u64> = sum(&[(2,Some(u64::MAX))]);
    const SUM_OVERFLOW: Option<u64> = sum(&[(1,Some(u64::MAX)),(1,Some(1))]);
    const EXACT_MAX: Option<u64> = sum(&[(1,Some(u64::MAX)),(1,Some(0))]);
    assert_eq!(UNKNOWN,None,"较小word帧未知也拒绝完整父和");
    assert_eq!(ZERO_UNKNOWN,None);
    assert_eq!(PRODUCT_OVERFLOW,None);
    assert_eq!(SUM_OVERFLOW,None);
    assert_eq!(EXACT_MAX,Some(u64::MAX));
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(SUM_OVERFLOW.ok_or(size_error),Err(size_error));
    // 这里只核query最后同一叶表达式，不声称固定真实query整体Err动态可达。
    assert_eq!(checked_add(u64::MAX,1).ok_or(size_error),Err(size_error));
    assert_eq!(checked_add(u64::MAX,0).ok_or(size_error),Ok(u64::MAX));
    std::println!("07B实际const聚合未知/0×None/乘加溢出拒绝；最后checked_add/ok_or仅叶表达式验证，真实query其他Err由静态调用链核验");
}
