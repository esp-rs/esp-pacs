#[doc = "Register `RTC_GPIO_STATUS_W1TS` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 10:31 - RTC GPIO 0 ~ 21 interrupt status write 1 to set"]
    #[inline(always)]
    pub fn rtc_gpio_status_int_w1ts(
        &mut self,
    ) -> crate::FieldWriter<'_, RTC_GPIO_STATUS_W1TS_SPEC, 22, u32> {
        <crate::FieldWriter<'_, RTC_GPIO_STATUS_W1TS_SPEC, 22, u32>>::new(self, 10)
    }
}
#[doc = "`RTC_GPIO_STATUS_W1TS` register"]
pub struct RTC_GPIO_STATUS_W1TS_SPEC;
unsafe impl crate::RegisterSpec for RTC_GPIO_STATUS_W1TS_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
