//! 验证驱动的逆关系oracle：按孩子反求父、奇偶列归属及完整覆盖核结果。
//! 不调用生产word/step，不以相同前向emitter生成期望packed。

extern crate std;
use std::vec;

pub fn verify_heap_packed(keys: &[u64], packed: &[u64]) {
    let n = keys.len();
    let nodes = if n == 0 { 0 } else { n+n-1 };
    assert_eq!(packed.len(),nodes+nodes);
    if n == 0 { return; }
    let (left,right) = packed.split_at(nodes);
    let mut parents = vec![0_usize;nodes];
    let mut sources = vec![0_usize;n];
    let mut branches = 0;
    let mut leaves = 0;
    for i in 0..nodes {
        if right[i] == 0 {
            let source = usize::try_from(left[i]).unwrap();
            assert!(source<n);
            assert_eq!(source+nodes/2,i,"源逆关系");
            sources[source] += 1;
            leaves += 1;
        } else {
            branches += 1;
            assert_ne!(left[i],right[i]);
            for (child,odd) in [(left[i],true),(right[i],false)] {
                let child = usize::try_from(child).unwrap();
                assert!(i<child && child<nodes);
                assert_eq!((child-1)/2,i,"孩子反求父");
                assert_eq!(child%2==1,odd,"奇偶决定左右列");
                parents[child] += 1;
            }
        }
    }
    assert_eq!(branches,n-1);
    assert_eq!(leaves,n);
    assert_eq!(parents[0],0);
    assert!(parents[1..].iter().all(|count| *count==1),"完整非根父覆盖");
    assert!(sources.iter().all(|count| *count==1),"每个来源出现恰一次");
    // 每个非根反求出的父槽必须含该孩子，不只依赖正向扫描的计数。
    for child in 1..nodes {
        let parent = (child-1)/2;
        let recorded = if child%2==1 { left[parent] } else { right[parent] };
        assert_eq!(recorded,u64::try_from(child).unwrap());
    }
}
