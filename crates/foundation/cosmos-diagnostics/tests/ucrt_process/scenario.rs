/// 五个真实 CRT 场景；顺序与脚本产物门禁对应。
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Scenario { Prefix, Budget, Concurrent, WritePipe, FlushPipe }
impl Scenario {
    pub const ALL:[Self;5]=[Self::Prefix,Self::Budget,Self::Concurrent,Self::WritePipe,Self::FlushPipe];
    pub fn name(self)->&'static str {match self {Self::Prefix=>"prefix",Self::Budget=>"budget",Self::Concurrent=>"concurrent",Self::WritePipe=>"write-pipe",Self::FlushPipe=>"flush-pipe"}}
    pub fn parse(s:&str)->Option<Self>{Self::ALL.into_iter().find(|v|v.name()==s)}
    pub fn pipe(self)->bool{matches!(self,Self::WritePipe|Self::FlushPipe)}
}
pub const PREFIX:&[u8]=b"host:";
pub const FIRST:&[u8]="诊断甲\n".as_bytes();
pub const SECOND:&[u8]="诊断乙\n".as_bytes();
