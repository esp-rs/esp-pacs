#[doc = "Register `STATUS2_W1TC` writer"]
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
    #[doc = "Bits 0:2 - Configures whether or not to clear the interrupt status register GPIO_STATUS2_INTERRUPT of GPIO64 ~ GPIO66. - Bit64 ~ bit66 are corresponding to GPIO64 ~ GPIO66. Bitxx ~ bitxx is invalid. - If the value 1 is written to a bit here, the corresponding bit in GPIO_STATUS2_INTERRUPT will be cleared. \\item Recommended operation: use this register to clear GPIO_STATUS2_INTERRUPT."]
    #[inline(always)]
    pub fn status2_w1tc(&mut self) -> crate::FieldWriter<'_, STATUS2_W1TC_SPEC, 3> {
        <crate::FieldWriter<'_, STATUS2_W1TC_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`STATUS2_W1TC` register"]
pub struct STATUS2_W1TC_SPEC;
unsafe impl crate::RegisterSpec for STATUS2_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
