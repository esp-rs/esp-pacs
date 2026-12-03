#[doc = "Register `RTC_GPIO_ENABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_GPIO_ENABLE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 10:31 - RTC GPIO 0 ~ 21 enable"]
    #[inline(always)]
    pub fn rtc_gpio_enable(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 10) & 0x003f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 10:31 - RTC GPIO 0 ~ 21 enable"]
    #[inline(always)]
    pub fn rtc_gpio_enable(&mut self) -> crate::FieldWriter<'_, RTC_GPIO_ENABLE_SPEC, 22, u32> {
        <crate::FieldWriter<'_, RTC_GPIO_ENABLE_SPEC, 22, u32>>::new(self, 10)
    }
}
#[doc = "`RTC_GPIO_ENABLE` register"]
pub struct RTC_GPIO_ENABLE_SPEC;
unsafe impl crate::RegisterSpec for RTC_GPIO_ENABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
