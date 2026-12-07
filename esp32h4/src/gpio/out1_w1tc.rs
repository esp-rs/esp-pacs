#[doc = "Register `OUT1_W1TC` writer"]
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
    #[doc = "Bits 0:11 - Configures whether or not to clear the output register GPIO_OUT1_REG of GPIO32 ~ GPIO43 output.\\\\ 0: Not clear\\\\ 1: The corresponding bit in GPIO_OUT1_REG will be cleared.\\\\ Bit32 ~ bit43 are corresponding to GPIO32 ~ GPIO43. Bitxx ~ bitxx is invalid. \\\\ Recommended operation: use this register to clear GPIO_OUT1_REG. \\\\"]
    #[inline(always)]
    pub fn out1_w1tc(&mut self) -> crate::FieldWriter<'_, OUT1_W1TC_SPEC, 12, u16> {
        <crate::FieldWriter<'_, OUT1_W1TC_SPEC, 12, u16>>::new(self, 0)
    }
}
#[doc = "`OUT1_W1TC` register"]
pub struct OUT1_W1TC_SPEC;
unsafe impl crate::RegisterSpec for OUT1_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
