#[doc = "Register `M0_STATUS_CLR` writer"]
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
    #[doc = "Bit 0 - Configures to clear exception status."]
    #[inline(always)]
    pub fn m0_exception_status_clr(&mut self) -> crate::BitWriter<'_, M0_STATUS_CLR_SPEC> {
        <crate::BitWriter<'_, M0_STATUS_CLR_SPEC>>::new(self, 0)
    }
}
#[doc = "`M0_STATUS_CLR` register"]
pub struct M0_STATUS_CLR_SPEC;
unsafe impl crate::RegisterSpec for M0_STATUS_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
