#[doc = "Register `ENABLE1_W1TS` writer"]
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
    #[doc = "Bits 0:11 - Configures whether or not to set the output enable register GPIO_ENABLE1_REG of GPIO32 ~ GPIO43.\\\\ 0: Not set\\\\ 1: The corresponding bit in GPIO_ENABLE1_REG will be set to 1\\\\ Bit32 ~ bit43 are corresponding to GPIO32 ~ GPIO43. Bitxx ~ bitxx is invalid. \\\\ Recommended operation: use this register to set GPIO_ENABLE1_REG.\\\\"]
    #[inline(always)]
    pub fn enable1_w1ts(&mut self) -> crate::FieldWriter<'_, ENABLE1_W1TS_SPEC, 12, u16> {
        <crate::FieldWriter<'_, ENABLE1_W1TS_SPEC, 12, u16>>::new(self, 0)
    }
}
#[doc = "`ENABLE1_W1TS` register"]
pub struct ENABLE1_W1TS_SPEC;
unsafe impl crate::RegisterSpec for ENABLE1_W1TS_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
