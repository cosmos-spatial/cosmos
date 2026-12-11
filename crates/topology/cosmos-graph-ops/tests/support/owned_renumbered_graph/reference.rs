//! u128完整B/D/E审计；新四报价递归从类型表与旧单一来源组合，不用新生产A/Q自证。
use cosmos_graph_schema::{VertexKind as V,EdgeKind as E,DirectedRenumberingRequest};
use cosmos_foundation::CancellationState;
use super::reference_arithmetic::{size as s,maximum};

fn standard()->u128{maximum(&[
    s::<&[u64]>()+s::<usize>()+s::<Option<&u64>>(),3*s::<usize>()+s::<bool>(),3*s::<u64>()+s::<bool>(),
    2*s::<*const DirectedRenumberingRequest<'_,'_>>()+s::<bool>()])}
fn mapping_support(include_u8_get:bool)->u128{
    let schema=cosmos_index::u64_schema_support_costs::<V,E>().unwrap();let bitmap=cosmos_index::u8_bitmap_check_support_costs().unwrap();let wide=cosmos_memory::loan_control_costs::<u64>().unwrap();let narrow=cosmos_memory::loan_control_costs::<u8>().unwrap();let v=cosmos_index::permutation_read_support_costs::<V>().unwrap();let e=cosmos_index::permutation_read_support_costs::<E>().unwrap();
    let mut terms=vec![schema.scalar,schema.domain,schema.layout,schema.loan,schema.two_buffer_cost_query,bitmap.bytes,bitmap.prepare,bitmap.reset,bitmap.mark,bitmap.layout,bitmap.two_buffer_cost_query,
        wide.len,wide.capacity,wide.slice,wide.append,wide.truncate,wide.mut_slice,wide.fill,narrow.len,narrow.capacity,narrow.slice,narrow.append,narrow.truncate,narrow.mut_slice,narrow.fill,v.check_domains,v.to_new,e.check_domains,e.to_new].into_iter().map(u128::from).collect::<Vec<_>>();
    if include_u8_get{terms.extend([s::<&[u64]>()+s::<usize>()+s::<Option<&u64>>(),s::<&[u8]>()+s::<usize>()+s::<Option<&u8>>(),3*s::<usize>()+s::<bool>(),3*s::<u64>()+s::<bool>()]);}else{terms.push(standard());}maximum(&terms)
}
pub fn schema_q()->u128{
    let support=maximum(&[cosmos_memory::buffer_layout_capacity_control_cost::<u64>().unwrap() as u128,cosmos_memory::buffer_layout_for_capacity_control_cost::<u64>().unwrap() as u128,
        s::<&[usize]>()+s::<usize>()+s::<Option<&usize>>(),s::<&mut[usize]>()+s::<usize>()+s::<Option<&mut usize>>(),s::<&[u64]>()+s::<usize>()+s::<Option<(&[u64],&[u64])>>()]);
    super::reference_schema::all()+maximum(&[cosmos_graph_schema::directed_topology_schema_control_cost().unwrap() as u128,cosmos_graph_schema::vertex_u64_property_control_cost().unwrap() as u128,cosmos_graph_schema::edge_u64_property_control_cost().unwrap() as u128,cosmos_graph_schema::directed_origins_schema_control_cost().unwrap() as u128,cosmos_graph_schema::directed_reference_property_control_cost().unwrap() as u128,support])
}
pub fn checker_q()->u128{
    super::reference_check::all()+maximum(&[schema_q(),mapping_support(false),
        cosmos_graph_schema::directed_topology_schema_control_cost().unwrap() as u128,cosmos_graph_schema::vertex_u64_property_control_cost().unwrap() as u128,cosmos_graph_schema::edge_u64_property_control_cost().unwrap() as u128,cosmos_graph_schema::directed_origins_schema_control_cost().unwrap() as u128,cosmos_graph_schema::directed_reference_property_control_cost().unwrap() as u128,
        cosmos_index::permutation_control_cost::<V>().unwrap() as u128,cosmos_index::permutation_control_cost::<E>().unwrap() as u128,
        cosmos_graph_checker::directed_u64_columns_renumbering_control_cost().unwrap() as u128,cosmos_graph_checker::directed_origins_renumbering_control_cost().unwrap() as u128,cosmos_graph_checker::directed_reference_columns_renumbering_control_cost().unwrap() as u128,cosmos_graph_checker::directed_topology_checker_control_cost().unwrap() as u128,
        cosmos_runtime::resource_entry_control_cost::<u64>().unwrap() as u128,cosmos_runtime::resource_entry_control_cost::<u8>().unwrap() as u128])
}
pub fn result_q()->u128{
    let schema=cosmos_index::u64_schema_support_costs::<V,E>().unwrap();let support=maximum(&[schema.scalar as u128,schema.domain as u128,schema.two_buffer_cost_query as u128,cosmos_runtime::shared_result_query_planning_control_cost(Some(schema.two_buffer_cost_query)).unwrap() as u128,cosmos_memory::shared_control_layout_control_cost::<u64>().unwrap() as u128,standard()]);
    super::reference_publish::all()+maximum(&[schema_q(),support,cosmos_graph_schema::directed_topology_schema_control_cost().unwrap() as u128,cosmos_graph_schema::directed_origins_schema_control_cost().unwrap() as u128,cosmos_runtime::shared_result_control_cost::<u64>().unwrap() as u128])
}
/// 修改后的私有Ops父已由crate内独参验证；这里明确引用实际业务子价。
pub fn operation_q()->u128{u128::from(cosmos_graph_ops::directed_renumbered_graph_operation_control_cost().unwrap())}
fn host_support()->u128{
    let schema=cosmos_index::u64_schema_support_costs::<V,E>().unwrap();let bitmap=cosmos_index::u8_bitmap_check_support_costs().unwrap();
    maximum(&[schema.scalar as u128,schema.layout as u128,schema.two_buffer_cost_query as u128,bitmap.bytes as u128,bitmap.layout as u128,bitmap.two_buffer_cost_query as u128,
        cosmos_memory::buffer_layout_for_capacity_control_cost::<u64>().unwrap() as u128,cosmos_memory::buffer_layout_for_capacity_control_cost::<u8>().unwrap() as u128,cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>().unwrap() as u128,cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u8>().unwrap() as u128,cosmos_memory::shared_control_layout_control_cost::<u64>().unwrap() as u128,
        cosmos_foundation::error_new_control_cost().unwrap() as u128,cosmos_foundation::cancellation_token_control_cost().unwrap() as u128,
        s::<&CancellationState>()+s::<Option<&CancellationState>>()+s::<cosmos_foundation::CancellationToken<'_>>(),s::<&cosmos_foundation::Result<cosmos_graph_checker::DirectedRenumberedGraphResult>>()+s::<bool>()])
}
fn stage_support()->u128{maximum(&[host_support(),s::<&CancellationState>()+s::<&core::sync::atomic::AtomicBool>()+s::<bool>()+s::<core::sync::atomic::Ordering>()+s::<()>(),2*s::<&super::stage::Mode>()+s::<bool>(),3*s::<u64>()+s::<bool>(),s::<&[u64]>()+s::<usize>()+s::<Option<&u64>>()+s::<Option<u64>>()])}

#[test]
fn full_parent_and_recursive_query_reference_in_u128(){
    let expected=[schema_q(),checker_q(),result_q(),super::reference_host::parent()+operation_q().max(host_support()),super::reference_stage::parent()+operation_q().max(stage_support())];
    let actual=[cosmos_graph_schema::directed_renumbered_graph_schema_control_cost().unwrap(),cosmos_graph_checker::directed_renumbered_graph_checker_control_cost().unwrap(),cosmos_graph_checker::directed_renumbered_graph_result_control_cost().unwrap(),super::cost::host_control_cost().unwrap(),super::stage_cost::control_cost().unwrap()];
    for(i,(&wide,&value))in expected.iter().zip(actual.iter()).enumerate(){assert_eq!(u64::try_from(wide).unwrap(),value,"完整第{i}组H/Q独参");}
    println!("RBF09G_COST schema={} checker={} result={} host={} stage={} operation_quote={}",actual[0],actual[1],actual[2],actual[3],actual[4],operation_q());
    println!("RBF09G_SIZE request={} layout={} candidate={} checked={} prepared={} result={} reader={}",s::<DirectedRenumberingRequest<'_,'_>>(),s::<cosmos_graph_schema::DirectedRenumberedGraphLayout>(),s::<cosmos_graph_schema::DirectedRenumberedGraphCandidateView<'_>>(),s::<cosmos_graph_checker::CheckedDirectedRenumberedGraph<'_,'_,'_,'_>>(),s::<cosmos_graph_checker::PreparedDirectedRenumberedGraph<'_>>(),s::<cosmos_graph_checker::DirectedRenumberedGraphResult>(),s::<cosmos_graph_checker::DirectedRenumberedGraphReader<'_>>());
}

#[test]
fn raw_b_and_distinct_work_publication_peaks_have_u128_reference(){
    for input in [super::fixtures::rich(),super::fixtures::empty(u64::MAX),super::fixtures::isolated(),super::fixtures::long()]{
        let n=input.n as u128;let m=input.sources.len() as u128;let lv=input.vt.len() as u128;let le=input.et.len() as u128;
        let b=s::<CancellationState>()+8*[input.sources.len(),input.targets.len(),input.pv.len(),input.pe.len(),input.vf.len(),input.vv.len(),input.ef.len(),input.ev.len(),input.vo.len(),input.vt.len(),input.eo.len(),input.et.len(),input.er.len(),input.rv.len()].into_iter().map(|x|x as u128).sum::<u128>()+[input.vp.len(),input.ep.len(),input.rp.len()].into_iter().map(|x|x as u128).sum::<u128>();
        assert_eq!(u64::try_from(b).unwrap(),input.borrowed().unwrap());
        let v=8*n;let e=8*m;let bitmap=(n.max(m)+7)/8;let f=8*(9*n+10*m+lv+le+8);let scratch=v+e+bitmap+n+m;
        let work=scratch+f+2*e+(2*v+2*e).max(8*(n+1+lv+m+1+le)).max(v+e);let publication=f+cosmos_memory::SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes() as u128;
        let plan=super::planning::workspace_plan(input.n,input.sources.len() as u64,input.vt.len() as u64,input.et.len() as u64).unwrap();let actual=super::planning::dynamic_bound(&plan).unwrap();assert_eq!(actual,(u64::try_from(work.max(publication)).unwrap(),u64::try_from(work).unwrap(),u64::try_from(publication).unwrap()));
    }
}
