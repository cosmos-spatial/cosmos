use cosmos_index::Domain;
// 若错误改成协变类型标记，此函数便可编译；真实不变K必须拒绝。
fn reject_subtyping(domain: Domain<fn(&())>) -> Domain<fn(&'static ())> {
    domain
}
fn main() {}
