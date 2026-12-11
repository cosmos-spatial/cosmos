//! 独立u128参考逐项区分形参、保留局部与完整返回；不调用生产公式求expected。

extern crate std;
use cosmos_foundation::{Error, Result};
use crate::u64_cost::contract::{Oracle, algorithm, leaves, planning, source};

mod loan;
mod bitmap;
mod permutation;
mod host;

fn s<T>() -> u128 { core::mem::size_of::<T>() as u128 }
fn frame(parameters: &[u128], locals: &[u128], returned: u128, fallible: bool, children: &[u128]) -> u128 {
    parameters.iter().chain(locals).copied().chain(core::iter::once(returned))
        .chain(core::iter::once(if fallible { s::<Error>() } else { 0 }))
        .try_fold(0u128,u128::checked_add).unwrap()
        .checked_add(children.iter().copied().max().unwrap_or(0)).unwrap()
}

#[test]
fn independent_u128_all_new_and_shared_chains_match_actual_types() {
    let mut o = Oracle::default();
    leaves::populate(&mut o); source::populate(&mut o); algorithm::populate(&mut o); planning::populate(&mut o);
    let l64 = loan::reference::<u64>(&o); let l8 = loan::reference::<u8>(&o);
    let b = bitmap::reference(&o,&l8);
    let a = permutation::reference(&o,&l64,&b);
    let (plan,run) = host::reference(&o,&b,&a);
    let leaf = crate::u64_cost::leaves::compute().unwrap();
    let source = crate::u64_cost::source::compute::<u8>(&leaf).unwrap();
    let actual64 = crate::u64_cost::loan::compute::<u64>().unwrap();
    let actual8 = crate::u64_cost::loan::compute::<u8>().unwrap();
    for (expected,actual) in [(&l64,&actual64),(&l8,&actual8)] {
        for (name,e,p) in [("len",expected.len,actual.len),("capacity",expected.capacity,actual.capacity),
            ("slice",expected.slice,actual.slice),("append",expected.append,actual.append),
            ("truncate",expected.truncate,actual.truncate),("mut_slice",expected.mut_slice,actual.mut_slice),
            ("fill",expected.fill,actual.fill)] { assert_eq!(e,u128::from(p),"Loan具名子链{name}"); }
    }
    let actual_b = super::bitmap::compute(&leaf,&actual8).unwrap();
    for (name,e,p) in [("bytes",b.bytes,actual_b.bytes),("prepare",b.prepare,actual_b.prepare),
        ("reset_step",b.reset_step,actual_b.reset_step),("reset",b.reset,actual_b.reset),("mark",b.mark,actual_b.mark)] {
        assert_eq!(e,u128::from(p),"Bitmap具名子链{name}");
    }
    let actual_a = super::algorithm::compute::<u8>(&leaf,&actual64,&source,&actual_b).unwrap();
    for (name,e,p) in [("write",a.write,actual_a.write),("step",a.step,actual_a.step),("check",a.check,actual_a.check),
        ("adapt",a.adapt,actual_a.adapt),("len",a.len,actual_a.len),("to_old",a.to_old,actual_a.to_old),("to_new",a.to_new,actual_a.to_new)] {
        assert_eq!(e,u128::from(p),"Permutation具名子链{name}");
    }
    let actual = crate::permutation_control_cost::<u8>().unwrap();
    assert_eq!(u128::from(actual),plan.max(run));
    assert_eq!(crate::u64_index_control_cost::<u8>().unwrap(),1604,"05A已有数值保持");
    std::println!("C05B={actual}; Cplan={plan}; Crun={run}; Ccheck={}; Cadapt={}; Cstep={}; Creset={}; Cfill={}",a.check,a.adapt,a.step,b.reset,l64.fill);
    std::println!("PV={}; R_PV={}; BD={}; BR={}; PB={}; RB={}; L64={}; L8={}; Layout64={}; Layout8={}; Error={}; R_unit={}",
        s::<crate::PermutationView<'_,'_,'_,'_,u8>>(),s::<Result<crate::PermutationView<'_,'_,'_,'_,u8>>>(),
        s::<cosmos_memory::Bitmap<'_,cosmos_memory::Dirty>>(),s::<cosmos_memory::Bitmap<'_,cosmos_memory::Ready>>(),
        s::<core::result::Result<cosmos_memory::Bitmap<'_,cosmos_memory::Dirty>,(Error,cosmos_memory::LoanBuffer<'_,u8>)>>(),
        s::<core::result::Result<cosmos_memory::Bitmap<'_,cosmos_memory::Ready>,(Error,cosmos_memory::Bitmap<'_,cosmos_memory::Dirty>)>>(),
        s::<cosmos_memory::LoanBuffer<'_,u64>>(),s::<cosmos_memory::LoanBuffer<'_,u8>>(),s::<cosmos_memory::BufferLayout<u64>>(),
        s::<cosmos_memory::BufferLayout<u8>>(),s::<Error>(),s::<Result<()>>());
}

#[test]
fn independent_u128_write_loan_projection_reuses_existing_reference() {
    const QUOTED: Option<crate::U64LoanWriteSupportCosts> = crate::u64_loan_write_support_costs();
    let mut o = Oracle::default();
    leaves::populate(&mut o);
    let expected = loan::reference::<u64>(&o);
    let actual = QUOTED.unwrap();
    for (name,observed,reference) in [
        ("capacity",actual.capacity,expected.capacity),("truncate",actual.truncate,expected.truncate),
        ("fill_to",actual.fill_to,expected.fill),("as_mut_slice",actual.as_mut_slice,expected.mut_slice),
    ] { assert_eq!(u128::from(observed),reference,"06B写Loan投影{name}"); }
    std::println!("06B写Loan投影={actual:?}");
}

#[test]
fn independent_u128_bitmap_support_projection_reuses_existing_references() {
    const QUOTED: Option<crate::U8BitmapCheckSupportCosts> = crate::u8_bitmap_check_support_costs();
    let mut o = Oracle::default();
    leaves::populate(&mut o);
    let l8 = loan::reference::<u8>(&o);
    let bitmap = bitmap::reference(&o,&l8);
    let support_reference = crate::schema_support_cost::contract::reference::planning;
    support_reference(&mut o);
    // 复用既有独立参考，但Layout的完整类型必须以u8重新实取。
    leaves::layout::<u8>(&mut o);
    crate::schema_support_cost::contract::reference::layout_queries::<u8>(&mut o);
    let actual = QUOTED.unwrap();
    let expected = [bitmap.bytes,bitmap.prepare,bitmap.reset,bitmap.mark,
        o.get("layout").max(o.get("support_allocation_bytes")),o.get("support_two_buffer_query")];
    let observed = [actual.bytes,actual.prepare,actual.reset,actual.mark,actual.layout,actual.two_buffer_cost_query];
    assert_eq!(observed.map(u128::from),expected,"六字段必须分别来自既有唯一计算式");
    std::println!("06C0位图支持六字段={observed:?}; Layout.for_capacity={}; allocation_bytes={}",
        o.get("layout"),o.get("support_allocation_bytes"));
}

#[test]
fn independent_u128_permutation_read_projection_and_shared_source() {
    use crate::{Domain, PermutationView};
    let mut o = Oracle::default();
    leaves::populate(&mut o);
    source::populate(&mut o);
    let l64 = loan::reference::<u64>(&o);
    let l8 = loan::reference::<u8>(&o);
    let b = bitmap::reference(&o,&l8);
    let a = permutation::reference(&o,&l64,&b);
    let pointer = 2*s::<*const Domain<u8>>() + s::<bool>();
    let domains = s::<&PermutationView<'_,'_,'_,'_,u8>>() + 2*s::<&Domain<u8>>() +
        s::<bool>() + s::<Result<()>>() + s::<Error>() + pointer.max(o.get("error"));
    const READ: Option<crate::PermutationReadSupportCosts> = crate::permutation_read_support_costs::<u8>();
    let actual = READ.unwrap();
    assert_eq!(u128::from(actual.to_new),a.to_new);
    assert_eq!(u128::from(actual.check_domains),domains);
    assert_eq!(super::read::ptr_eq::<u8>().map(u128::from),Some(pointer));
    assert_eq!(super::read::check_domains::<u8>(u64::MAX),None);
    let leaf = crate::u64_cost::leaves::compute().unwrap();
    assert_eq!(super::read::to_new::<u8>(&leaf,u64::MAX,1),None);
    // 借用型K不增加static或trait前件。
    fn borrowed_kind<'a>(_: &'a u8) -> Option<crate::PermutationReadSupportCosts> {
        crate::permutation_read_support_costs::<&'a u8>()
    }
    assert!(borrowed_kind(&7).is_some());
    std::println!("09B读取投影={actual:?}; 独立domains={domains}; 旧to_new={}",a.to_new);
}

mod to_old_support;
