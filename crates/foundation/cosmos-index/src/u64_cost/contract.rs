//! 测试专用独立宽整数参考：按参数、局部、返回和子帧分别建立有向调用图。
//! 不调用生产公式或宏；覆盖审查仍须逐项核对真实实现，算术相等不能替代它。

extern crate std;

use std::collections::BTreeMap;
use cosmos_foundation::Error;

pub(crate) mod leaves;
pub(crate) mod source;
pub(crate) mod algorithm;
pub(crate) mod planning;

fn s<T>() -> u128 { core::mem::size_of::<T>() as u128 }

#[derive(Default)]
pub(crate) struct Oracle { values: BTreeMap<&'static str,u128> }

impl Oracle {
    pub(crate) fn frame(&mut self, name: &'static str, parameters: &[u128], locals: &[u128], returned: u128, fallible: bool, children: &[&str]) {
        let own = parameters.iter().chain(locals.iter()).copied()
            .chain(core::iter::once(returned))
            .chain(core::iter::once(if fallible { s::<Error>() } else { 0 }))
            .try_fold(0u128,u128::checked_add).expect("参考尺寸可由u128表示");
        let child = children.iter().map(|name| self.get(name)).max().unwrap_or(0);
        self.values.insert(name,own.checked_add(child).unwrap());
    }
    pub(crate) fn get(&self, name: &str) -> u128 { *self.values.get(name).expect("子帧须先建立") }
}

#[test]
fn actual_layouts_and_independent_u128_frame_graph_match_inline_const() {
    let mut oracle = Oracle::default();
    leaves::populate(&mut oracle);
    source::populate(&mut oracle);
    algorithm::populate(&mut oracle);
    planning::populate(&mut oracle);
    // 单独核非主导路径，避免最终max掩盖某个较小子链的算术遗漏。
    let leaf = super::leaves::compute().unwrap();
    let loan = super::loan::compute::<u64>().unwrap();
    let source = super::source::compute::<u8>(&leaf).unwrap();
    let algorithms = super::algorithm::compute::<u8>(&leaf,&loan,&source).unwrap();
    for (name,actual) in [
        ("error",leaf.error),("observe",leaf.observe),("read",leaf.read),
        ("to_usize",leaf.to_usize),("to_u64",leaf.to_u64),("count",leaf.count),
        ("base_to_usize",leaf.base_to_usize),("base_to_u64",leaf.base_to_u64),
        ("base_add",leaf.base_add),("native_add",leaf.native_add),
        ("loan_len",loan.len),("loan_capacity",loan.capacity),("loan_slice",loan.slice),
        ("loan_append",loan.append),("loan_truncate",loan.truncate),
        ("source_new",source.new),("source_len",source.len),("source_position",source.position),
        ("source_resolve",source.resolve),("source_read",source.read),("source_key",source.key),
        ("view_source_at",source.source_at),("view_key_at",source.key_at_rank),("view_len",source.view_len),
        ("sort",algorithms.sort),("lower",algorithms.lower),("upper",algorithms.upper),
        ("equal",algorithms.equal),("group",algorithms.group),("prefix",algorithms.prefix),
        ("layout",super::layout::compute::<u64>().unwrap()),
        ("old_query",super::old_query::compute().unwrap()),
    ] { assert_eq!(u128::from(actual),oracle.get(name),"独立参考子链{name}"); }
    let expected = oracle.get("plan").max(oracle.get("run"));
    let actual = crate::u64_index_control_cost::<u8>().unwrap();
    assert_eq!(u128::from(actual),expected);
    std::println!("C05={actual}; Cplan={}; Crun={}; Csort={}; Cpass={}; Cchunk={}; Src={}; View={}; Loan={}; Cursor={}; Error={}; R_u64={}",
        oracle.get("plan"),oracle.get("run"),oracle.get("sort"),oracle.get("pass"),oracle.get("chunk"),
        s::<crate::U64KeySource<'_,u8>>(),s::<crate::SortedIndices<'_,'_,'_,u8>>(),
        s::<cosmos_memory::LoanBuffer<'_,u64>>(),s::<crate::merge_cursor::MergeCursor>(),s::<Error>(),s::<cosmos_foundation::Result<u64>>());
    std::println!("宿主增量实际布局：&Src={}; &[u64]={}; Layout={}; Token={}; R_View={}; R_slice={}; R_Range={}; R_Pos={}; R_unit={}; ledger={}; &ledger={}",
        s::<&crate::U64KeySource<'_,u8>>(),s::<&[u64]>(),s::<cosmos_memory::BufferLayout<u64>>(),s::<cosmos_foundation::CancellationToken<'_>>(),
        s::<cosmos_foundation::Result<crate::SortedIndices<'_,'_,'_,u8>>>(),s::<cosmos_foundation::Result<&[u64]>>(),
        s::<cosmos_foundation::Result<core::ops::Range<u64>>>(),s::<cosmos_foundation::Result<crate::Position<'_,u8>>>(),
        s::<cosmos_foundation::Result<()>>(),s::<cosmos_runtime::ResourceLedger>(),s::<&cosmos_runtime::ResourceLedger>());
}
