#[doc = "Register `SHA256_CONTINUE` writer"]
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
    #[doc = "Bit 0 - Write 1 to continue the SHA-256 operation with subsequent blocks."]
    #[inline(always)]
    pub fn sha256_continue(&mut self) -> crate::BitWriter<'_, SHA256_CONTINUE_SPEC> {
        <crate::BitWriter<'_, SHA256_CONTINUE_SPEC>>::new(self, 0)
    }
}
#[doc = "`SHA256_CONTINUE` register"]
pub struct SHA256_CONTINUE_SPEC;
unsafe impl crate::RegisterSpec for SHA256_CONTINUE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
