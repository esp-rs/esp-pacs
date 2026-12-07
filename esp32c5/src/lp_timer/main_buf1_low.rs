#[doc = "Register `MAIN_BUF1_LOW` reader"]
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
    #[doc = "Bits 0:31 - RTC timer buffer1 low bits register"]
    #[inline(always)]
    pub fn main_timer_buf1_low(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`MAIN_BUF1_LOW` register"]
pub struct MAIN_BUF1_LOW_SPEC;
unsafe impl crate::RegisterSpec for MAIN_BUF1_LOW_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
