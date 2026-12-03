#[doc = "Register `SOFT_JTAG_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable JTAG authentication mode. \\\\0: Disable \\\\1: Enable \\\\"]
    #[inline(always)]
    pub fn soft_jtag_ctrl(&mut self) -> crate::BitWriter<'_, SOFT_JTAG_CTRL_SPEC> {
        <crate::BitWriter<'_, SOFT_JTAG_CTRL_SPEC>>::new(self, 0)
    }
}
#[doc = "`SOFT_JTAG_CTRL` register"]
pub struct SOFT_JTAG_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SOFT_JTAG_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
