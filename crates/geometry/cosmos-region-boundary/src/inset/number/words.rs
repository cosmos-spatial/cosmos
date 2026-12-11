use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{IntegerSign, RationalRef, field_integer};

/// 三个定宽整数乘积字只用于给现有精确整数原语供料。
pub(super) struct Words {
    sign: IntegerSign,
    limbs: [u32; 6],
}

impl Words {
    pub(super) fn new(n: i128) -> Self { Self::product(n, 1) }

    pub(super) fn product(n: i128, scale: u64) -> Self {
        let sign = if n == 0 || scale == 0 { IntegerSign::Zero }
            else if n < 0 { IntegerSign::Negative } else { IntegerSign::Positive };
        let magnitude = n.unsigned_abs();
        let scale = u128::from(scale);
        let low = u128::from(magnitude as u64) * scale;
        let high = (magnitude >> 64) * scale + (low >> 64);
        let limbs = [low as u32, (low >> 32) as u32,
            high as u32, (high >> 32) as u32, (high >> 64) as u32, (high >> 96) as u32];
        Self { sign, limbs }
    }

    pub(super) fn view(&self, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, 'static>> {
        let len = self.limbs.iter().rposition(|&w| w != 0).map_or(0, |i| i + 1);
        field_integer(self.sign, &self.limbs[..len], cancel)
    }
}
