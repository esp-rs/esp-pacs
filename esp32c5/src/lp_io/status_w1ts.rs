#[doc = "Register `STATUS_W1TS` writer"]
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
    #[doc = "Bits 0:7 - Configures whether or not to set the interrupt status register LP_IO_STATUS_INT of GPIO0 ~ GPIO7.\\\\ - Bit0 is corresponding to GPIO0, bit1 is corresponding to GPIO1, and etc. - If the value 1 is written to a bit here, the corresponding bit in LP_IO_STATUS_INT will be set to 1. - Recommended operation: use this register to set LP_IO_STATUS_INT."]
    #[inline(always)]
    pub fn status_w1ts(&mut self) -> crate::FieldWriter<'_, STATUS_W1TS_SPEC, 8> {
        <crate::FieldWriter<'_, STATUS_W1TS_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`STATUS_W1TS` register"]
pub struct STATUS_W1TS_SPEC;
unsafe impl crate::RegisterSpec for STATUS_W1TS_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
