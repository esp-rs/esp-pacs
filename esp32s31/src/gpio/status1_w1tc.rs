#[doc = "Register `STATUS1_W1TC` writer"]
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
    #[doc = "Bits 0:31 - Configures whether or not to clear the interrupt status register GPIO_STATUS1_INTERRUPT of GPIO32 ~ GPIO63. - Bit32 ~ bit63 are corresponding to GPIO32 ~ GPIO63. Bitxx ~ bitxx is invalid. - If the value 1 is written to a bit here, the corresponding bit in GPIO_STATUS1_INTERRUPT will be cleared. \\item Recommended operation: use this register to clear GPIO_STATUS1_INTERRUPT."]
    #[inline(always)]
    pub fn status1_w1tc(&mut self) -> crate::FieldWriter<'_, STATUS1_W1TC_SPEC, 32, u32> {
        <crate::FieldWriter<'_, STATUS1_W1TC_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`STATUS1_W1TC` register"]
pub struct STATUS1_W1TC_SPEC;
unsafe impl crate::RegisterSpec for STATUS1_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
