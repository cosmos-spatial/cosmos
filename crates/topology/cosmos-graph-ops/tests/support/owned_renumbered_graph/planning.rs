use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_graph_schema::DirectedRenumberedGraphLayout;
use cosmos_memory::{BufferLayout,SharedControlLayout,bitmap_storage_bytes};
pub type Plan=(BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u8>,BufferLayout<u8>,BufferLayout<u8>,BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u64>,DirectedRenumberedGraphLayout,SharedControlLayout<u64>);
pub type Peak=(u64,u64,u64);
/// 十一实际Layout逐项规划；R不决定存储，所有尺寸先受检，O(1)，无申请。
pub fn workspace_plan(n:u64,m:u64,lv:u64,le:u64)->Result<Plan>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let larger=n>m;let bits=if larger{n}else{m};
    let byte_count_result=bitmap_storage_bytes(bits);let byte_count=byte_count_result?;
    let mut checked=cosmos_foundation::checked::checked_usize_to_u64(byte_count);let mut numeric=checked.ok_or(size_error);let bitmap_bytes=numeric?;
    checked=n.checked_add(1);numeric=checked.ok_or(size_error);let n_plus_one=numeric?;
    checked=m.checked_add(1);numeric=checked.ok_or(size_error);let m_plus_one=numeric?;
    let mut requested64=BufferLayout::<u64>::for_capacity(n);let vertex=requested64?;
    requested64=BufferLayout::<u64>::for_capacity(m);let edge=requested64?;
    requested64=BufferLayout::<u64>::for_capacity(n_plus_one);let vertex_offsets=requested64?;
    requested64=BufferLayout::<u64>::for_capacity(lv);let vertex_targets=requested64?;
    requested64=BufferLayout::<u64>::for_capacity(m_plus_one);let edge_offsets=requested64?;
    requested64=BufferLayout::<u64>::for_capacity(le);let edge_targets=requested64?;
    let mut requested8=BufferLayout::<u8>::for_capacity(bitmap_bytes);let bitmap=requested8?;
    requested8=BufferLayout::<u8>::for_capacity(n);let vertex_presence=requested8?;
    requested8=BufferLayout::<u8>::for_capacity(m);let edge_presence=requested8?;
    let full_result=DirectedRenumberedGraphLayout::new(n,m,lv,le);let full=full_result?;
    let control_result=SharedControlLayout::<u64>::for_type();let control=control_result?;
    let assembled=(vertex,edge,bitmap,vertex_presence,edge_presence,vertex_offsets,vertex_targets,edge_offsets,edge_targets,full,control);Ok(assembled)
}
/// D=max(S+f+2e+max(2v+2e,vo+vt+eo+et,v+e), f+c)，真实不共存阶段不叠加。
/// 所有实际Layout字节先取得；O(1)，无申请/账目副作用，受检溢出为容量错。
pub fn dynamic_bound(plan:&Plan)->Result<Peak>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let vertex=&plan.0;let edge=&plan.1;let bitmap=&plan.2;let vertex_presence=&plan.3;let edge_presence=&plan.4;
    let vertex_offsets=&plan.5;let vertex_targets=&plan.6;let edge_offsets=&plan.7;let edge_targets=&plan.8;let full_ref=&plan.9;let control_ref=&plan.10;
    let allocation=full_ref.allocation_layout();let allocation_ref=&allocation;
    let v=vertex.allocation_bytes();let e=edge.allocation_bytes();let b=bitmap.allocation_bytes();let pv=vertex_presence.allocation_bytes();let pe=edge_presence.allocation_bytes();
    let vo=vertex_offsets.allocation_bytes();let vt=vertex_targets.allocation_bytes();let eo=edge_offsets.allocation_bytes();let et=edge_targets.allocation_bytes();let f=allocation_ref.allocation_bytes();let c=control_ref.allocation_bytes();
    let mut checked;let mut numeric;let mut subtotal;
    macro_rules! plus{($a:expr,$b:expr)=>{{checked=($a).checked_add($b);numeric=checked.ok_or(size_error);numeric?}};}
    macro_rules! times{($a:expr,$b:expr)=>{{checked=($a).checked_mul($b);numeric=checked.ok_or(size_error);numeric?}};}
    subtotal=plus!(v,e);subtotal=plus!(subtotal,b);subtotal=plus!(subtotal,pv);let scratch=plus!(subtotal,pe);
    let endpoints=times!(e,2);subtotal=times!(v,2);let scalar=plus!(subtotal,endpoints);
    subtotal=plus!(vo,vt);subtotal=plus!(subtotal,eo);let origins=plus!(subtotal,et);let references=plus!(v,e);
    let mut larger=origins>scalar;let mut stage=scalar;if larger{stage=origins;}larger=references>stage;if larger{stage=references;}
    subtotal=plus!(scratch,f);let check=subtotal;subtotal=plus!(subtotal,endpoints);let work=plus!(subtotal,stage);
    let publication=plus!(f,c);let _=check;larger=publication>work;let peak=if larger{publication}else{work};let assembled=(peak,work,publication);Ok(assembled)
}
