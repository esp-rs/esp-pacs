#[doc = "Register `XTS_RELEASE` writer"]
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
    #[doc = "Bit 0 - Set this bit to release encrypted result to mspi. This action should only be asserted when manual encryption status is 2. After this action, manual encryption status will become 3."]
    #[inline(always)]
    pub fn spi_xts_release(&mut self) -> crate::BitWriter<'_, XTS_RELEASE_SPEC> {
        <crate::BitWriter<'_, XTS_RELEASE_SPEC>>::new(self, 0)
    }
}
#[doc = "`XTS_RELEASE` register"]
pub struct XTS_RELEASE_SPEC;
unsafe impl crate::RegisterSpec for XTS_RELEASE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
