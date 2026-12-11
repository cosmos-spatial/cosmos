/// 选定输入在一个真实开面上的材料成员。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i8)]
pub enum MaterialMember {
    Outside = 0,
    Inside = 1,
}
