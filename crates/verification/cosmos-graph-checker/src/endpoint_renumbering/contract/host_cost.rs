//! 十个完整新宿主父；旧C05B/E03B/J只支配串行子链，不抵扣新持有对象。
use cosmos_foundation::{CancellationState as CS, CancellationToken as T, Error, ErrorCode, Result as R, checked::checked_add};
use cosmos_graph_schema::{DirectedGraphSource as S, VertexKind as V, EdgeKind as E, directed_topology_schema_control_cost};
use cosmos_index::{Domain as D, PermutationView as M, permutation_control_cost,
    u64_schema_support_costs, u8_bitmap_check_support_costs};
use cosmos_memory::{BufferLayout, Building, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, LedgerSnapshot, two_buffer_control_cost, resource_entry_control_cost};
use super::host::{Plan, Outcome};
use super::super::{directed_endpoint_renumbering_control_cost, cost::arithmetic::{size as s, sum, maximum}};

type X64 = BufferLayout<u64>;
type X8 = BufferLayout<u8>;
type W64<'l> = BudgetedBuffer<'l,u64,Building>;
type W8<'l> = BudgetedBuffer<'l,u8,Building>;

pub(super) const fn frames() -> [Option<u64>;10] {
    [
        sum(&[(6,s::<&[u64]>()),(1,s::<&CS>()),(14,s::<u64>()),(1,s::<T<'_>>()),(1,s::<usize>()),
            (1,s::<Option<u64>>()),(1,s::<R<u64>>()),(2,s::<Error>()),(1,s::<R<Plan>>()),(1,s::<Plan>()),
            (2,s::<X64>()),(1,s::<X8>()),(1,s::<R<ResourceLedger>>()),(1,s::<ResourceLedger>()),
            (1,s::<&ResourceLedger>()),(2,s::<R<()>>()),(2,s::<R<Outcome>>())]),
        sum(&[(6,s::<&[u64]>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())]),
        sum(&[(1,s::<&[u64]>()),(2,s::<usize>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())]),
        sum(&[(4,s::<u64>()),(1,s::<bool>()),(1,s::<R<X64>>()),(2,s::<X64>()),(1,s::<R<X8>>()),(1,s::<X8>()),
            (1,s::<R<usize>>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(1,s::<Plan>()),(1,s::<R<Plan>>()),(2,s::<Error>())]),
        sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(3,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>())]),
        sum(&[(2,s::<u64>()),(6,s::<&[u64]>()),(2,s::<X64>()),(1,s::<X8>()),(1,s::<&ResourceLedger>()),(1,s::<T<'_>>()),
            (2,s::<R<S<'_>>>()),(2,s::<S<'_>>()),(2,s::<&S<'_>>()),(1,s::<R<W64<'_>>>()),(2,s::<W64<'_>>()),
            (1,s::<R<W8<'_>>>()),(1,s::<W8<'_>>()),(2,s::<R<()>>()),(1,s::<Error>())]),
        sum(&[(2,s::<&S<'_>>()),(2,s::<&[u64]>()),(2,s::<&mut W64<'_>>()),(1,s::<&mut W8<'_>>()),(1,s::<T<'_>>()),
            (2,s::<&D<V>>()),(2,s::<&D<E>>()),(2,s::<LoanBuffer<'_,u64>>()),(2,s::<LoanBuffer<'_,u8>>()),
            (1,s::<R<M<'_,'_,'_,'_,V>>>()),(1,s::<M<'_,'_,'_,'_,V>>()),(1,s::<R<M<'_,'_,'_,'_,E>>>()),(1,s::<M<'_,'_,'_,'_,E>>()),
            (1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(2,s::<R<()>>()),(1,s::<Error>())]),
        sum(&[(4,s::<R<()>>()),(1,s::<&ResourceLedger>()),(1,s::<T<'_>>()),(3,s::<Error>()),
            (1,s::<LedgerSnapshot>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>())]),
        sum(&[(1,s::<W64<'_>>()),(1,s::<()>() )]),
        sum(&[(1,s::<W8<'_>>()),(1,s::<()>() )]),
    ]
}
pub(super) const fn parent() -> Option<u64> {
    let f = frames();
    sum(&[(1,f[0]),(1,f[1]),(1,f[2]),(1,f[3]),(1,f[4]),(1,f[5]),(1,f[6]),(1,f[7]),(1,f[8]),(1,f[9])])
}
pub(super) const fn q_token() -> Option<u64> {
    sum(&[(1,s::<&CS>()),(1,s::<Option<&CS>>()),(1,s::<T<'_>>())])
}
/// 两完整支持来源先成功；显补真实两个Q03B，不能因G记录含字段就当覆盖。
pub(super) const fn k() -> Option<u64> {
    let schema = match u64_schema_support_costs::<V,E>() { Some(value) => value, None => return None };
    let bitmap = match u8_bitmap_check_support_costs() { Some(value) => value, None => return None };
    maximum(&[Some(schema.two_buffer_cost_query),Some(bitmap.bytes),Some(bitmap.layout),Some(bitmap.two_buffer_cost_query)])
}

/// E=Ahost+max(G,E64,E8,J64,J8,Cendpoint,PV,PE,K,Qtoken)，O(1)，无申请。
pub(super) fn host_control_cost() -> R<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = directed_topology_schema_control_cost();
    let mut child = numeric?;
    numeric = two_buffer_control_cost::<u64>();
    let mut candidate = numeric?;
    let mut larger = candidate > child;
    if larger { child = candidate; }
    numeric = two_buffer_control_cost::<u8>(); candidate = numeric?;
    larger = candidate > child; if larger { child = candidate; }
    numeric = resource_entry_control_cost::<u64>(); candidate = numeric?;
    larger = candidate > child; if larger { child = candidate; }
    numeric = resource_entry_control_cost::<u8>(); candidate = numeric?;
    larger = candidate > child; if larger { child = candidate; }
    numeric = directed_endpoint_renumbering_control_cost(); candidate = numeric?;
    larger = candidate > child; if larger { child = candidate; }
    numeric = permutation_control_cost::<V>(); candidate = numeric?;
    larger = candidate > child; if larger { child = candidate; }
    numeric = permutation_control_cost::<E>(); candidate = numeric?;
    larger = candidate > child; if larger { child = candidate; }
    let mut checked = const { k() }; numeric = checked.ok_or(size_error); candidate = numeric?;
    larger = candidate > child; if larger { child = candidate; }
    checked = const { q_token() }; numeric = checked.ok_or(size_error); candidate = numeric?;
    larger = candidate > child; if larger { child = candidate; }
    checked = const { parent() }; numeric = checked.ok_or(size_error);
    let parent = numeric?;
    checked = checked_add(parent,child); numeric = checked.ok_or(size_error);
    numeric
}
