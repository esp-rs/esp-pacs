#[doc = "Register `RELEASE` writer"]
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
    #[doc = "Bit 0 - Set this bit to release the manual encrypted result, after that the result will be visible to spi"]
    #[inline(always)]
    pub fn release(&mut self) -> crate::BitWriter<'_, RELEASE_SPEC> {
        <crate::BitWriter<'_, RELEASE_SPEC>>::new(self, 0)
    }
}
#[doc = "`RELEASE` register"]
pub struct RELEASE_SPEC;
unsafe impl crate::RegisterSpec for RELEASE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
