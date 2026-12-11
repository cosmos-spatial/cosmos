/// 盒界来源于原片段端点，或闭弧在该侧的轴向极值。
#[derive(Clone, Copy, Default)]
#[repr(u8)]
pub(super) enum BoundSource {
    #[default]
    Start = 0,
    End = 1,
    AxisExtremum = 2,
}
