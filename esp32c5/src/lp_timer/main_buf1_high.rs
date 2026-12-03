#[doc = "Register `MAIN_BUF1_HIGH` reader"]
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
    #[doc = "Bits 0:15 - RTC timer buffer1 high bits register"]
    #[inline(always)]
    pub fn main_timer_buf1_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`MAIN_BUF1_HIGH` register"]
pub struct MAIN_BUF1_HIGH_SPEC;
unsafe impl crate::RegisterSpec for MAIN_BUF1_HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
