//! 仅迁移的二/四/三分区成功、边界及保持；旧K/M费用和筛选不变。
use crate::{NaturalCapacity,rational_workspace::{split_rational_outputs,split_rational_workspace},contract::numeric_partitions::split_square_scratch};
#[test]
fn migrated_partitions_preserve_exact_k_and_non_strict_m_tail_contracts() {
    let c=NaturalCapacity::for_max_bits(32).unwrap();
    let mut two=[7,8];let (n,d)=split_rational_outputs(&mut two,&c,&c).unwrap();assert_eq!((n.len(),d.len()),(1,1));
    for mut raw in [std::vec![7],std::vec![7,8,9]] {let before=raw.clone();assert!(split_rational_outputs(&mut raw,&c,&c).is_err());assert_eq!(raw,before);}
    let mut four=[1,2,3,4];let (g,x,y,z)=split_rational_workspace(&mut four,&c,&c).unwrap();assert_eq!((g.len(),x.len(),y.len(),z.len()),(1,1,1,1));
    for mut raw in [std::vec![1,2,3],std::vec![1,2,3,4,5]] {let before=raw.clone();assert!(split_rational_workspace(&mut raw,&c,&c).is_err());assert_eq!(raw,before);}
    let mut three=[1,2,3];let (s,r,c_tail)=split_square_scratch(&mut three,&c,&c,&c).unwrap();assert_eq!((s.len(),r.len(),c_tail.len()),(1,1,1));
    let mut longer=[1,2,3,4];let (s,r,c_tail)=split_square_scratch(&mut longer,&c,&c,&c).unwrap();assert_eq!((s.len(),r.len(),c_tail.len()),(1,1,2));
    let mut short=[1,2];assert!(split_square_scratch(&mut short,&c,&c,&c).is_err());assert_eq!(short,[1,2]);
}
