#[doc = "Register `BUFFER_%s` writer"]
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
    #[doc = "Bits 0:7 - Data buffers for encryption."]
    #[inline(always)]
    pub fn buffer(&mut self) -> crate::FieldWriter<'_, BUFFER__SPEC, 8> {
        <crate::FieldWriter<'_, BUFFER__SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`BUFFER_%s` register"]
pub struct BUFFER__SPEC;
unsafe impl crate::RegisterSpec for BUFFER__SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
