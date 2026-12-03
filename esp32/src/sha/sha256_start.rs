#[doc = "Register `SHA256_START` writer"]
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
    #[doc = "Bit 0 - Write 1 to start an SHA-256 operation on the first message block."]
    #[inline(always)]
    pub fn sha256_start(&mut self) -> crate::BitWriter<'_, SHA256_START_SPEC> {
        <crate::BitWriter<'_, SHA256_START_SPEC>>::new(self, 0)
    }
}
#[doc = "`SHA256_START` register"]
pub struct SHA256_START_SPEC;
unsafe impl crate::RegisterSpec for SHA256_START_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
