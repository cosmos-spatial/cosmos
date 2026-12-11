use core::{ffi::{c_int,c_uint,c_void},mem::size_of};
use crate::{StderrOutcome as O,ucrt::{api::Ucrt,ffi::UcrtFile,locked::LockedFile}};
use super::{arithmetic::frame,frames,query,standard};
fn n<T>()->u128 {size_of::<T>() as u128}
fn eq(actual:Option<u64>,expected:u128) {assert_eq!(actual.map(u128::from),Some(expected));}

#[test]
fn independent_u128_standard_chain() {
    let s=n::<&[u8]>();let ps=n::<*const[u8]>();let p=n::<*const u8>();let u=n::<usize>();
    let f=n::<*mut UcrtFile>();let fc=n::<*const UcrtFile>();let p0=n::<*const()>();let b=n::<bool>();let z=n::<()>();let tuple=n::<(*const u8,)>();
    let meta0=ps+u;let meta=ps+u+meta0;let len=s+ps+u+meta;
    let castunit=p+p0;let trans=p0+u;let addr=p+p0+u+castunit.max(trans);
    let arm=p+u+b+addr;let select=tuple+2*z+b+arm;let cn=fc+p+tuple+2*z+b+select;
    for (actual,expected) in [
        (standard::ptr_meta(),meta0),(standard::metadata(),meta),(standard::len(),len),
        (standard::as_ptr(),s+ps+p),(standard::cast_void(),p+n::<*const c_void>()),
        (standard::cast_const(),f+fc),(standard::cast_unit(),castunit),(standard::transmute(),trans),
        (standard::addr(),addr),(standard::runtime_arm(),arm),(standard::select(),select),
        (standard::const_null(),cn),(standard::is_null(),f+fc+b+(f+fc).max(cn))] {eq(actual,expected);}
}

#[test]
fn independent_u128_frames_ffi_and_entire_backend() {
    let s=n::<&[u8]>();let rb=n::<&mut Ucrt>();let u=n::<usize>();let i=n::<c_int>();let b=n::<bool>();
    let pe=n::<*mut c_int>();let f=n::<*mut UcrtFile>();let v=n::<*const c_void>();let p=n::<*const u8>();
    let g=n::<LockedFile<'_,Ucrt>>();let rg=n::<&mut LockedFile<'_,Ucrt>>();let o=n::<O>();let z=n::<()>();
    let hp=s+z+rb+2*o;let hw=s+rb+u+4*i+5*b+pe+f+p+v+g+rg+2*o;
    let ha=rb+f+2*g;let he=rg+v+2*u+rb+f+i+2*b+o;let hd=rg+rb+f+z;
    for (actual,expected) in [(frames::public(),hp),(frames::worker::<Ucrt>(),hw),
        (frames::acquire::<Ucrt>(),ha),(frames::emit::<Ucrt>(),he),(frames::drop_guard::<Ucrt>(),hd)] {eq(actual,expected);}
    let ffi=[i,pe+i,2*i,n::<c_uint>()+f,f+z,v+3*u+f,f+i,f+z];
    for (actual,expected) in frames::ffi().into_iter().zip(ffi) {eq(actual,expected);eq(frames::adapter::<Ucrt>(actual),rb+2*expected);}
    let ps=n::<*const[u8]>();let fc=n::<*const UcrtFile>();let p0=n::<*const()>();
    let len=s+ps+u+(ps+u)+(ps+u);
    let addr=p+p0+u+(p+p0).max(p0+u);let arm=p+u+b+addr;
    let select=n::<(*const u8,)>()+2*z+b+arm;
    let cn=fc+p+n::<(*const u8,)>()+2*z+b+select;let null=f+fc+b+(f+fc).max(cn);
    let a=ffi.map(|x|rb+2*x);
    let children=[len,a[0],a[1],a[2],a[3],null,s+ps+p,p+v,ha+a[4],he+a[5].max(a[6]),hd+a[7]];
    for (actual,expected) in query::children::<Ucrt>().into_iter().zip(children) {eq(actual,expected);}
    let peak=children.into_iter().max().expect("固定非空费用子链");
    eq(query::stderr_backend_control_cost(),hp+hw+peak);
}

#[test]
fn every_actual_child_can_dominate_and_none_never_hides() {
    let f=frames::ffi();
    let parent_sets: &[(Option<u64>, &[Option<u64>])] = &[
        (frames::worker::<Ucrt>(),&query::children::<Ucrt>()),
        (frames::emit::<Ucrt>(),&[frames::adapter::<Ucrt>(f[5]),frames::adapter::<Ucrt>(f[6])]),
        (Some(17),&[standard::cast_const(),standard::const_null()]),
        (Some(24),&[standard::cast_unit(),standard::transmute()]),
    ];
    for (held,children) in parent_sets {
        for index in 0..children.len() {
            let mut values=[Some(0);11];
            let slice=&mut values[..children.len()];
            slice[index]=Some(10000+index as u64);
            assert_eq!(frame(&[(1,*held)],slice),held.map(|h|h+10000+index as u64));
            slice[index]=None;assert_eq!(frame(&[(1,*held)],slice),None);
        }
    }
}

#[test]
fn strict_arithmetic_rejects_zero_times_none_and_every_overflow() {
    assert_eq!(frame(&[(0,None)],&[]),None);
    assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX)),(1,Some(1))],&[]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);
    assert_eq!(frame(&[],&[Some(u64::MAX),None]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[Some(0)]),Some(0));
}
