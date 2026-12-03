#[doc = "Register `TIME_LOW1` reader"]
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
    #[doc = "Bits 0:31 - Stores the lower 32 bits of RTC timer 1."]
    #[inline(always)]
    pub fn timer_value1_low(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`TIME_LOW1` register"]
pub struct TIME_LOW1_SPEC;
unsafe impl crate::RegisterSpec for TIME_LOW1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
