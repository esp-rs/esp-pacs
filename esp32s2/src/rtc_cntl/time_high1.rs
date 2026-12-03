#[doc = "Register `TIME_HIGH1` reader"]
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
    #[doc = "Bits 0:15 - Stores the higher 16 bits of RTC timer."]
    #[inline(always)]
    pub fn timer_value1_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`TIME_HIGH1` register"]
pub struct TIME_HIGH1_SPEC;
unsafe impl crate::RegisterSpec for TIME_HIGH1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
