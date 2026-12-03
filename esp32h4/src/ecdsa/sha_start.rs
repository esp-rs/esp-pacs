#[doc = "Register `SHA_START` writer"]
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
    #[doc = "Bit 0 - Write 1 to start the first caculation of SHA Calculator in ECDSA Accelerator. This bit will be self-cleared after configuration."]
    #[inline(always)]
    pub fn sha_start(&mut self) -> crate::BitWriter<'_, SHA_START_SPEC> {
        <crate::BitWriter<'_, SHA_START_SPEC>>::new(self, 0)
    }
}
#[doc = "`SHA_START` register"]
pub struct SHA_START_SPEC;
unsafe impl crate::RegisterSpec for SHA_START_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
