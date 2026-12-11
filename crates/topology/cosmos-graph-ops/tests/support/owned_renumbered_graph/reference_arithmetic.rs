//! 独立u128计算路径；与生产Option<u64>实现分开，最终才核u64可表示性。
pub const fn size<T>()->u128{core::mem::size_of::<T>() as u128}
pub const fn sum(terms:&[(u128,u128)])->u128{let mut at=0;let mut total=0u128;while at<terms.len(){let term=match terms[at].0.checked_mul(terms[at].1){Some(v)=>v,None=>panic!("独参u128乘法溢出")};total=match total.checked_add(term){Some(v)=>v,None=>panic!("独参u128加法溢出")};at+=1;}total}
pub const fn maximum(values:&[u128])->u128{let mut at=0;let mut top=0;while at<values.len(){if values[at]>top{top=values[at];}at+=1;}top}
