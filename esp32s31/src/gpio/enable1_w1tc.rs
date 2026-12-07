#[doc = "Register `ENABLE1_W1TC` writer"]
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
    #[doc = "Bits 0:31 - Configures whether or not to clear the output enable register GPIO_ENABLE1_REG of GPIO32 ~ GPIO63. \\\\ 0: Not clear\\\\ 1: The corresponding bit in GPIO_ENABLE1_REG will be cleared\\\\ Bit32 ~ bit63 are corresponding to GPIO32 ~ GPIO63. Bitxx ~ bitxx is invalid. \\\\ Recommended operation: use this register to clear GPIO_ENABLE1_REG.\\\\"]
    #[inline(always)]
    pub fn enable1_w1tc(&mut self) -> crate::FieldWriter<'_, ENABLE1_W1TC_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ENABLE1_W1TC_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ENABLE1_W1TC` register"]
pub struct ENABLE1_W1TC_SPEC;
unsafe impl crate::RegisterSpec for ENABLE1_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
