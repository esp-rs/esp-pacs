#[doc = "Register `ENABLE2_W1TS` writer"]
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
    #[doc = "Bits 0:2 - Configures whether or not to set the output enable register GPIO_ENABLE2_REG of GPIO64 ~ GPIO66.\\\\ 0: Not set\\\\ 1: The corresponding bit in GPIO_ENABLE2_REG will be set to 1\\\\ Bit64 ~ bit66 are corresponding to GPIO64 ~ GPIO66. Bitxx ~ bitxx is invalid. \\\\ Recommended operation: use this register to set GPIO_ENABLE2_REG.\\\\"]
    #[inline(always)]
    pub fn enable2_w1ts(&mut self) -> crate::FieldWriter<'_, ENABLE2_W1TS_SPEC, 3> {
        <crate::FieldWriter<'_, ENABLE2_W1TS_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`ENABLE2_W1TS` register"]
pub struct ENABLE2_W1TS_SPEC;
unsafe impl crate::RegisterSpec for ENABLE2_W1TS_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
