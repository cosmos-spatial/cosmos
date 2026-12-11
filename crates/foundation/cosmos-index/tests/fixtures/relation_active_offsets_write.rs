#![forbid(unsafe_code)]
use cosmos_foundation::CancellationToken;
use cosmos_index::{Domain,check_relation_structure};
fn main() {
    let source = Domain::<u8>::new(1);
    let target = Domain::<u16>::new(1);
    let mut offsets = [0,1];
    let targets = [0];
    let view = check_relation_structure(&source,&target,&offsets,&targets,CancellationToken::empty()).unwrap();
    offsets[1] = 0;
    assert_eq!(view.len(),1);
}
