#[doc = "Register `SET_PARA_FINISH` writer"]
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
    #[doc = "Bit 0 - Configures whether to finish HMAC configuration. \\\\0: No effect \\\\1: Finish configuration"]
    #[inline(always)]
    pub fn set_para_end(&mut self) -> crate::BitWriter<'_, SET_PARA_FINISH_SPEC> {
        <crate::BitWriter<'_, SET_PARA_FINISH_SPEC>>::new(self, 0)
    }
}
#[doc = "`SET_PARA_FINISH` register"]
pub struct SET_PARA_FINISH_SPEC;
unsafe impl crate::RegisterSpec for SET_PARA_FINISH_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
