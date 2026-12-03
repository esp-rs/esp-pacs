#[doc = "Register `SHA512_START` writer"]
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
    #[doc = "Bit 0 - Write 1 to start an SHA-512 operation on the first message block."]
    #[inline(always)]
    pub fn sha512_start(&mut self) -> crate::BitWriter<'_, SHA512_START_SPEC> {
        <crate::BitWriter<'_, SHA512_START_SPEC>>::new(self, 0)
    }
}
#[doc = "`SHA512_START` register"]
pub struct SHA512_START_SPEC;
unsafe impl crate::RegisterSpec for SHA512_START_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
