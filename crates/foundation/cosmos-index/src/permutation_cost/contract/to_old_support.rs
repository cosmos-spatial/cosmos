use super::*;
#[test]
fn minimal_to_old_matches_independent_old_formula_and_full_query(){
 let mut o=Oracle::default();leaves::populate(&mut o);source::populate(&mut o);algorithm::populate(&mut o);planning::populate(&mut o);
 let l64=loan::reference::<u64>(&o);let l8=loan::reference::<u8>(&o);let b=bitmap::reference(&o,&l8);let a=permutation::reference(&o,&l64,&b);
 assert_eq!(u128::from(crate::permutation_to_old_control_cost::<u8>().unwrap()),a.to_old);
 let leaf=crate::u64_cost::leaves::compute().unwrap();let src=crate::u64_cost::source::compute::<u8>(&leaf).unwrap();
 assert_eq!(crate::permutation_to_old_control_cost::<u8>(),super::super::read::to_old::<u8>(&leaf,src.domain_resolve,src.domain_position));
 let full=crate::permutation_control_cost::<u8>().unwrap();assert!(full>=crate::permutation_to_old_control_cost::<u8>().unwrap());
}