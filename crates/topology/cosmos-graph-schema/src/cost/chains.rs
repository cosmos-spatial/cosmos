//! 由完整新父帧和已有五字段支持投影组成实际串行调用链；仅 const 求值。

use cosmos_index::U64SchemaSupportCosts;
use super::{frames as h, arithmetic::{sum, maximum}};

#[derive(Clone, Copy)]
pub(super) struct Chains {
    pub observe: Option<u64>, pub read64: Option<u64>, pub to_u64: Option<u64>,
    pub to_usize: Option<u64>, pub add64: Option<u64>,
    pub vertex_domain: Option<u64>, pub edge_domain: Option<u64>,
    pub source_step: Option<u64>, pub source_new: Option<u64>, pub source_endpoint: Option<u64>,
    pub layout_new: Option<u64>, pub layout_count: Option<u64>, pub layout_allocation: Option<u64>,
    pub layout_split: Option<u64>,
    pub view_new: Option<u64>, pub check_source: Option<u64>, pub read_edge: Option<u64>,
    pub source_value: Option<u64>, pub target_value: Option<u64>,
    pub offset_value: Option<u64>, pub out_edge_value: Option<u64>, pub query: Option<u64>,
}

pub(super) const fn compute(s: &U64SchemaSupportCosts) -> Chains {
    let observe = sum(&[(1,h::observe()),(1,Some(s.scalar))]);
    let read64 = sum(&[(1,h::read64()),(1,Some(s.scalar))]);
    let to_u64 = sum(&[(1,h::to_u64()),(1,Some(s.scalar))]);
    let to_usize = sum(&[(1,h::to_usize()),(1,Some(s.scalar))]);
    let add64 = sum(&[(1,h::add64()),(1,Some(s.scalar))]);
    let vertex_domain = h::vertex_domain();
    let edge_domain = h::edge_domain();
    let source_step = sum(&[(1,h::source_step()),(1,maximum(&[observe,read64]))]);
    let source_new = sum(&[(1,h::source_new()),(1,maximum(&[observe,to_u64,source_step,Some(s.domain),Some(s.scalar)]))]);
    let source_endpoint = sum(&[(1,h::source_endpoint()),(1,maximum(&[Some(s.domain),to_usize,read64]))]);
    let layout_new = sum(&[(1,h::layout_new()),(1,maximum(&[add64,to_usize,Some(s.layout)]))]);
    let layout_count = sum(&[(1,h::layout_count()),(1,Some(s.layout))]);
    let layout_allocation = h::layout_allocation();
    let layout_split = sum(&[(1,h::layout_split()),(1,maximum(&[layout_count,h::checked_split(),Some(s.scalar)]))]);
    let view_new = sum(&[(1,h::view_new()),(1,maximum(&[observe,vertex_domain,edge_domain,Some(s.domain),layout_new,layout_count,read64,Some(s.scalar)]))]);
    let check_source = sum(&[(1,h::check_source()),(1,maximum(&[h::source_ptr_eq(),Some(s.scalar)]))]);
    let read_edge = sum(&[(1,h::read_edge()),(1,maximum(&[edge_domain,Some(s.domain),to_usize,read64]))]);
    let source_value = sum(&[(1,h::edge_value()),(1,read_edge)]);
    let target_value = sum(&[(1,h::edge_value()),(1,read_edge)]);
    let offset_value = sum(&[(1,h::offset_value()),(1,maximum(&[vertex_domain,Some(s.domain),to_usize,read64,Some(s.scalar)]))]);
    let out_edge_value = sum(&[(1,h::out_edge_value()),(1,maximum(&[edge_domain,Some(s.domain),to_usize,read64,Some(s.scalar)]))]);
    let query = sum(&[(1,h::query()),(1,Some(s.scalar))]);
    Chains { observe,read64,to_u64,to_usize,add64,vertex_domain,edge_domain,source_step,source_new,
        source_endpoint,layout_new,layout_count,layout_allocation,layout_split,view_new,check_source,read_edge,
        source_value,target_value,offset_value,out_edge_value,query }
}

/// 实际最终聚合入口；所有链先完整计算，任一非主导未知仍拒绝完整报价。
pub(super) const fn aggregate(c: Chains) -> Option<u64> {
    maximum(&[c.observe,c.read64,c.to_u64,c.to_usize,c.add64,c.vertex_domain,c.edge_domain,
        c.source_step,c.source_new,c.source_endpoint,c.layout_new,c.layout_count,c.layout_allocation,c.layout_split,
        c.view_new,c.check_source,c.read_edge,c.source_value,c.target_value,c.offset_value,c.out_edge_value,c.query])
}

pub(super) const fn quote(support: Option<U64SchemaSupportCosts>) -> Option<u64> {
    match support { Some(support) => aggregate(compute(&support)), None => None }
}
