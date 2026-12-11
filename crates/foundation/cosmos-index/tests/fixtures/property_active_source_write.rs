//! 活跃属性借真实来源原值，禁止冲突写入。
use cosmos_index::U64KeySource;
fn main() {
    let mut values = [7_u64,11];
    let source = U64KeySource::<u8>::new(&values).unwrap();
    let property = source.scalar_property();
    values[0] = 99;
    assert_eq!(property.read(property.position(0).unwrap()).unwrap(),7);
}
