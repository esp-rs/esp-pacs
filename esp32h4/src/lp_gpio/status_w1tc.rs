#[doc = "Register `STATUS_W1TC` writer"]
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
    #[doc = "Bits 0:5 - Configures whether or not to clear the interrupt status register LP_GPIO_STATUS_INTERRUPT of LP_GPIO0 ~ LP_GPIO5. - Bit0 ~ bit5 are corresponding to LP_GPIO0 ~ LP_GPIO5. Bitxx ~ bitxx is invalid. - If the value 1 is written to a bit here, the corresponding bit in LP_GPIO_STATUS_INTERRUPT will be cleared. \\item Recommended operation: use this register to clear LP_GPIO_STATUS_INTERRUPT."]
    #[inline(always)]
    pub fn status_w1tc(&mut self) -> crate::FieldWriter<'_, STATUS_W1TC_SPEC, 6> {
        <crate::FieldWriter<'_, STATUS_W1TC_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`STATUS_W1TC` register"]
pub struct STATUS_W1TC_SPEC;
unsafe impl crate::RegisterSpec for STATUS_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
