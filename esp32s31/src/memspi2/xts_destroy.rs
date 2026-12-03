#[doc = "Register `XTS_DESTROY` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn xts_destroy(&mut self) -> crate::BitWriter<'_, XTS_DESTROY_SPEC> {
        <crate::BitWriter<'_, XTS_DESTROY_SPEC>>::new(self, 0)
    }
}
#[doc = "`XTS_DESTROY` register"]
pub struct XTS_DESTROY_SPEC;
unsafe impl crate::RegisterSpec for XTS_DESTROY_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
