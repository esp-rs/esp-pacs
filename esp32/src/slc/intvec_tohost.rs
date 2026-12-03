#[doc = "Register `INTVEC_TOHOST` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn slc0_tohost_intvec(&mut self) -> crate::FieldWriter<'_, INTVEC_TOHOST_SPEC, 8> {
        <crate::FieldWriter<'_, INTVEC_TOHOST_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn slc1_tohost_intvec(&mut self) -> crate::FieldWriter<'_, INTVEC_TOHOST_SPEC, 8> {
        <crate::FieldWriter<'_, INTVEC_TOHOST_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`INTVEC_TOHOST` register"]
pub struct INTVEC_TOHOST_SPEC;
unsafe impl crate::RegisterSpec for INTVEC_TOHOST_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
