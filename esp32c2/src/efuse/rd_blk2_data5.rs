#[doc = "Register `RD_BLK2_DATA5` reader"]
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
    #[doc = "Bits 0:31 - Store the bit \\[54:85\\] of ADC calibration data."]
    #[inline(always)]
    pub fn adc_calibration_2(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_BLK2_DATA5` register"]
pub struct RD_BLK2_DATA5_SPEC;
unsafe impl crate::RegisterSpec for RD_BLK2_DATA5_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
