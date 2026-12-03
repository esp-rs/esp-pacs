#[doc = "Register `DUTY_R` reader"]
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
    #[doc = "Bits 0:24 - This register represents the current duty cycle of the output signal for high-speed channel %s"]
    #[inline(always)]
    pub fn duty_r(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x01ff_ffff)
    }
}
#[doc = "`DUTY_R` register"]
pub struct DUTY_R_SPEC;
unsafe impl crate::RegisterSpec for DUTY_R_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
