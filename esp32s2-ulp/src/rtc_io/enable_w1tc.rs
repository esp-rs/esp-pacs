#[doc = "Register `ENABLE_W1TC` writer"]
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
    #[doc = "Bits 10:31 - GPIO0 ~ 21 output enable clear register. If the value 1 is written to a bit here, the corresponding bit in RTCIO_RTC_GPIO_ENABLE_REG will be cleared. Recommended operation: use this register to clear RTCIO_RTC_GPIO_ENABLE_REG."]
    #[inline(always)]
    pub fn reg_rtcio_reg_gpio_enable_w1tc(
        &mut self,
    ) -> crate::FieldWriter<'_, ENABLE_W1TC_SPEC, 22, u32> {
        <crate::FieldWriter<'_, ENABLE_W1TC_SPEC, 22, u32>>::new(self, 10)
    }
}
#[doc = "`ENABLE_W1TC` register"]
pub struct ENABLE_W1TC_SPEC;
unsafe impl crate::RegisterSpec for ENABLE_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
