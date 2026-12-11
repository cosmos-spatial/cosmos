use super::{ErrorFacts, Operation, Module, Site, Position, Trigger, Input, Resource, Publication, Cleanup};

/// 同次失败的有限自持事实；真实性和唯一终止边界由提供者承担。
///
/// 形成器对所有可表示组合安全有界，不认证业务声明。无任意文本、资源或借用，
/// 不从工作区重新取值；本体由调用者计量，引用不延长任何业务对象的寿命。
#[derive(Debug, Eq, PartialEq)]
pub struct TerminalFailureFacts {
    pub original: ErrorFacts,
    pub operation: Operation,
    pub module: Module,
    pub site: Site,
    pub position: Position,
    pub trigger: Trigger,
    pub input: Input,
    pub resource: Resource,
    pub publication: Publication,
    pub cleanup: Cleanup,
}
