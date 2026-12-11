#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum Tag { Ready=1,Go=2,Done=3,Exit=4 }
