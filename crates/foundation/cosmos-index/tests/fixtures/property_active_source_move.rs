//! 活跃属性借真实来源已有域，禁止移动来源。
use cosmos_index::U64KeySource;
fn main() {
    let source = U64KeySource::<u8>::new(&[7,11]).unwrap();
    let property = source.scalar_property();
    let moved = source;
    assert_eq!(property.len(),moved.len());
}
