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
    #[doc = "Bits 0:19 - This register stores the value of the maxinum duration time for the high level pulse. it is used in baudrate-detect process."]
    #[inline(always)]
    pub fn min_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
#[doc = "`HIGHPULSE` register"]
pub struct HIGHPULSE_SPEC;
unsafe impl crate::RegisterSpec for HIGHPULSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x000f_ffff;
}
