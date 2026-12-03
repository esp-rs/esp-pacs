#[doc = "Register `HIGHPULSE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:11 - Represents the maximum duration time for a high-level pulse. It is used for baud rate detection.\\\\Measurement unit: APB_CLK clock cycle."]
    #[inline(always)]
    pub fn min_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
#[doc = "`HIGHPULSE` register"]
pub struct HIGHPULSE_SPEC;
unsafe impl crate::RegisterSpec for HIGHPULSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0fff;
}
