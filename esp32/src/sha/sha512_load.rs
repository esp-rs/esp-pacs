#[doc = "Register `SHA512_LOAD` writer"]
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
    #[doc = "Bit 0 - Write 1 to finish the SHA-512 operation to calculate the final message hash."]
    #[inline(always)]
    pub fn sha512_load(&mut self) -> crate::BitWriter<'_, SHA512_LOAD_SPEC> {
        <crate::BitWriter<'_, SHA512_LOAD_SPEC>>::new(self, 0)
    }
}
#[doc = "`SHA512_LOAD` register"]
pub struct SHA512_LOAD_SPEC;
unsafe impl crate::RegisterSpec for SHA512_LOAD_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
