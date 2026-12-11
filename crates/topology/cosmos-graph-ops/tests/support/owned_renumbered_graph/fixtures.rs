//! 测试驱动数据；Vec/断言不冒受控宿主E。每个非空列独立拥有，不与state重叠。
use cosmos_foundation::{CancellationState,Result};
use super::{host::owned_graph_round_trip,finish::Outcome};
#[derive(Clone)]
pub struct Input{
    pub n:u64,pub r:u64,pub sources:Vec<u64>,pub targets:Vec<u64>,pub pv:Vec<u64>,pub pe:Vec<u64>,
    pub vf:Vec<u64>,pub vp:Vec<u8>,pub vv:Vec<u64>,pub ef:Vec<u64>,pub ep:Vec<u8>,pub ev:Vec<u64>,
    pub vo:Vec<u64>,pub vt:Vec<u64>,pub eo:Vec<u64>,pub et:Vec<u64>,pub er:Vec<u64>,pub rp:Vec<u8>,pub rv:Vec<u64>,
}
impl Input{
    pub fn run(&self,shortfall:u64,state:&CancellationState)->Result<Outcome>{
        owned_graph_round_trip(self.n,self.r,&self.sources,&self.targets,&self.pv,&self.pe,&self.vf,&self.vp,&self.vv,&self.ef,&self.ep,&self.ev,&self.vo,&self.vt,&self.eo,&self.et,&self.er,&self.rp,&self.rv,shortfall,state)
    }
    pub fn borrowed(&self)->Result<u64>{super::inputs::borrowed_bytes(&self.sources,&self.targets,&self.pv,&self.pe,&self.vf,&self.vp,&self.vv,&self.ef,&self.ep,&self.ev,&self.vo,&self.vt,&self.eo,&self.et,&self.er,&self.rp,&self.rv)}
}
pub fn rich()->Input{Input{
    n:4,r:4,sources:vec![0,1,0,2],targets:vec![1,1,1,0],pv:vec![2,0,3,1],pe:vec![1,3,0,2],
    vf:vec![10,20,30,40],vp:vec![1,1,0,1],vv:vec![0,u64::MAX,55,77],
    ef:vec![100,101,102,103],ep:vec![1,0,1,1],ev:vec![u64::MAX,444,0,8],
    vo:vec![0,2,2,3,5],vt:vec![2,1,0,2,2],eo:vec![0,0,2,3,3],et:vec![1,0,1],
    er:vec![0,3,2,1],rp:vec![1,0,1,1],rv:vec![0,555,3,2],
}}
pub fn empty(r:u64)->Input{Input{n:0,r,sources:vec![],targets:vec![],pv:vec![],pe:vec![],vf:vec![],vp:vec![],vv:vec![],ef:vec![],ep:vec![],ev:vec![],vo:vec![0],vt:vec![],eo:vec![0],et:vec![],er:vec![],rp:vec![],rv:vec![]}}
pub fn isolated()->Input{let mut input=empty(2);input.n=3;input.pv=vec![1,2,0];input.vf=vec![7,8,9];input.vp=vec![0,0,0];input.vv=vec![u64::MAX;3];input.vo=vec![0,0,0,0];input.rp=vec![0,0,0];input.rv=vec![u64::MAX;3];input}
pub fn long()->Input{
    let n=257u64;Input{n,r:2,sources:(0..n).collect(),targets:(0..n).map(|i|(i+1)%n).collect(),pv:(0..n).map(|i|(i+1)%n).collect(),pe:(0..n).map(|i|(i+3)%n).collect(),
        vf:(0..n).collect(),vp:vec![0;257],vv:vec![u64::MAX;257],ef:(0..n).map(|i|i*10).collect(),ep:vec![0;257],ev:vec![0;257],
        vo:vec![0;258],vt:vec![],eo:vec![0;258],et:vec![],er:vec![0;257],rp:vec![0;257],rv:vec![u64::MAX;257]}
}
