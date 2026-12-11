/// 验证设施的确定性失败分类；不进入生产业务 Error。
#[derive(Clone,Copy,Debug)]
pub enum FixtureError { Io, Protocol, Timeout, Unexpected, Linkage, Setup, Resource, Cost, Child, Thread, Reap }
impl From<std::io::Error> for FixtureError {fn from(_:std::io::Error)->Self{Self::Io}}
