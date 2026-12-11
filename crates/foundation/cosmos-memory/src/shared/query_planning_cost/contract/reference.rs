//! 测试专用独立u128调用图；不调用任何生产成本计算器或生产聚合求expected。

use core::{num::TryFromIntError,slice::Iter};
use std::collections::BTreeMap;
use cosmos_foundation::{Error,ErrorCode,Result};

fn s<T>() -> u128 { core::mem::size_of::<T>() as u128 }

fn frame(o: &mut BTreeMap<&'static str,u128>,name: &'static str,parameters: &[u128],
    locals: &[u128],returned: u128,fallible: bool,children: &[&str]) {
    let held = parameters.iter().chain(locals).copied().chain(core::iter::once(returned))
        .chain(core::iter::once(if fallible { s::<Error>() } else { 0 }))
        .try_fold(0_u128,u128::checked_add).unwrap();
    let child = children.iter().map(|name|*o.get(*name).expect("子节点须先独立建立")).max().unwrap_or(0);
    o.insert(name,held.checked_add(child).unwrap());
}

pub(super) fn build() -> BTreeMap<&'static str,u128> {
    type Pair = (u64,u64);
    type NativeResult = core::result::Result<u64,TryFromIntError>;
    let mut o = BTreeMap::new();
    frame(&mut o,"error",&[s::<ErrorCode>()],&[],s::<Error>(),false,&[]);
    frame(&mut o,"capacity",&[],&[],s::<Error>(),false,&["error"]);
    frame(&mut o,"size_of",&[],&[],s::<usize>(),false,&[]);
    frame(&mut o,"try_from",&[s::<usize>()],&[],s::<NativeResult>(),false,&[]);
    frame(&mut o,"result_ok",&[s::<NativeResult>()],&[],s::<Option<u64>>(),false,&[]);
    frame(&mut o,"base_convert",&[s::<usize>()],&[s::<NativeResult>()],s::<Option<u64>>(),false,
        &["try_from","result_ok"]);
    frame(&mut o,"native_add",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&[]);
    frame(&mut o,"native_mul",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&[]);
    frame(&mut o,"base_add",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&["native_add"]);
    frame(&mut o,"base_mul",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&["native_mul"]);
    // 独立函数项同样由语言保证为ZST，不能把它当成fn指针。
    fn callback_marker() {}
    let function_item = core::mem::size_of_val(&callback_marker) as u128;
    frame(&mut o,"ok_or_else",&[s::<Option<u64>>(),function_item],&[],s::<Result<u64>>(),true,&["capacity"]);
    frame(&mut o,"size",&[],&[s::<usize>(),s::<Option<u64>>()],s::<Result<u64>>(),true,
        &["size_of","base_convert","ok_or_else"]);
    frame(&mut o,"into_iter",&[s::<&[Pair]>()],&[],s::<Iter<'_,Pair>>(),false,&[]);
    frame(&mut o,"next",&[s::<&mut Iter<'_,Pair>>()],&[],s::<Option<&Pair>>(),false,&[]);
    frame(&mut o,"sum",&[s::<&[Pair]>()],&[
        // total/count/value/held_total/product/new_total分别保留。
        s::<u64>(),s::<u64>(),s::<u64>(),s::<u64>(),s::<u64>(),s::<u64>(),
        s::<Iter<'_,Pair>>(),s::<Iter<'_,Pair>>(),s::<&mut Iter<'_,Pair>>(),
        s::<Option<&Pair>>(),s::<&Pair>(),s::<&Pair>(),s::<Pair>(),
        s::<Option<u64>>(),s::<Option<u64>>(),s::<Result<u64>>(),s::<Result<u64>>(),s::<()>(),s::<()>(),
    ],s::<Result<u64>>(),true,&["into_iter","next","base_mul","base_add","ok_or_else"]);
    frame(&mut o,"query",&[],&[
        s::<[Pair;14]>(),14*s::<Pair>(),28*s::<u64>(),14*s::<Result<u64>>(),
        s::<&[Pair;14]>(),s::<&[Pair]>(),s::<Result<u64>>(),
    ],s::<Result<u64>>(),true,&["size","sum"]);
    o
}
