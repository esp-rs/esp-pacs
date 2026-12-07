#[doc = "Register `SHA_CONTINUE` writer"]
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
    #[doc = "Bit 0 - Write 1 to start the latter caculation of SHA Calculator in ECDSA Accelerator. This bit will be self-cleared after configuration."]
    #[inline(always)]
    pub fn sha_continue(&mut self) -> crate::BitWriter<'_, SHA_CONTINUE_SPEC> {
        <crate::BitWriter<'_, SHA_CONTINUE_SPEC>>::new(self, 0)
    }
}
#[doc = "`SHA_CONTINUE` register"]
pub struct SHA_CONTINUE_SPEC;
unsafe impl crate::RegisterSpec for SHA_CONTINUE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
