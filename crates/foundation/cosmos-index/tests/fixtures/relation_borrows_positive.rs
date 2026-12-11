#![forbid(unsafe_code)]
use cosmos_foundation::CancellationToken;
use cosmos_index::{Domain,check_relation_structure};

fn main() {
    let target = Domain::<u16>::new(3);
    let returned;
    {
        let source = Domain::<u8>::new(1);
        let mut offsets = [0,2];
        let mut targets = [2,1];
        {
            let view = check_relation_structure(&source,&target,&offsets,&targets,CancellationToken::empty()).unwrap();
            returned = view.target_at(source.position(0).unwrap(),1).unwrap();
        }
        // 单独目标位置不继续借源域、关系视图或任一表。
        offsets[1] = 0;
        targets[0] = 0;
        drop(source);
        assert_eq!(offsets,[0,0]); assert_eq!(targets,[0,1]);
    }
    assert_eq!(target.resolve(returned).unwrap(),1);
    let source = Domain::<u8>::new(1);
    let shared = [0,2];
    let view = check_relation_structure(&source,&target,&shared,&shared,CancellationToken::empty()).unwrap();
    assert_eq!(view.target_at(source.position(0).unwrap(),1).unwrap().index(),2);
}
