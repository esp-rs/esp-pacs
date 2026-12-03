#[doc = "Register `SET_INVALIDATE_JTAG` writer"]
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
    #[doc = "Bit 0 - Set this bit to clear calculation results in JTAG re-enable function under downstream mode."]
    #[inline(always)]
    pub fn set_invalidate_jtag(&mut self) -> crate::BitWriter<'_, SET_INVALIDATE_JTAG_SPEC> {
        <crate::BitWriter<'_, SET_INVALIDATE_JTAG_SPEC>>::new(self, 0)
    }
}
#[doc = "`SET_INVALIDATE_JTAG` register"]
pub struct SET_INVALIDATE_JTAG_SPEC;
unsafe impl crate::RegisterSpec for SET_INVALIDATE_JTAG_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
