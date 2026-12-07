#[doc = "Register `OUT_ENABLE_W1TS` writer"]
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
    #[doc = "Bits 0:7 - Configures whether or not to set the output enable register LP_IO_ENABLE_REG of GPIO0 ~ GPIO7.\\\\ - bit0 ~ bit7 are corresponding to GPIO0 ~ GPIO7. - If the value 1 is written to a bit here, the corresponding bit in LP_IO_ENABLE_REG will be set to 1. - Recommended operation: use this register to set LP_IO_ENABLE_REG."]
    #[inline(always)]
    pub fn enable_w1ts(&mut self) -> crate::FieldWriter<'_, OUT_ENABLE_W1TS_SPEC, 8> {
        <crate::FieldWriter<'_, OUT_ENABLE_W1TS_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`OUT_ENABLE_W1TS` register"]
pub struct OUT_ENABLE_W1TS_SPEC;
unsafe impl crate::RegisterSpec for OUT_ENABLE_W1TS_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
