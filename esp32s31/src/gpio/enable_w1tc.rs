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
    #[doc = "Bits 0:31 - Configures whether or not to clear the output enable register GPIO_ENABLE_REG of GPIO0 ~ GPIO31. \\\\ 0: Not clear\\\\ 1: The corresponding bit in GPIO_ENABLE_REG will be cleared\\\\ Bit0 ~ bit31 are corresponding to GPIO0 ~ GPIO31. Bitxx ~ bitxx is invalid. \\\\ Recommended operation: use this register to clear GPIO_ENABLE_REG.\\\\"]
    #[inline(always)]
    pub fn enable_w1tc(&mut self) -> crate::FieldWriter<'_, ENABLE_W1TC_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ENABLE_W1TC_SPEC, 32, u32>>::new(self, 0)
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
