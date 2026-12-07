#[doc = "Register `RTC_GPIO_IN` reader"]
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
    #[doc = "Bits 10:31 - GPIO0 ~ 21 input value. Bit10 corresponds to GPIO0, bit11 corresponds to GPIO1, etc. Each bit represents a pad input value, 1 for high level, and 0 for low level."]
    #[inline(always)]
    pub fn gpio_in_next(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 10) & 0x003f_ffff)
    }
}
#[doc = "`RTC_GPIO_IN` register"]
pub struct RTC_GPIO_IN_SPEC;
unsafe impl crate::RegisterSpec for RTC_GPIO_IN_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
