#[doc = "Register `SLCINTVEC_TOHOST` writer"]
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
    #[doc = "Bits 0:7 - The interrupt set bit of SLCHOST_SLC0_TOHOST_BITn_INT (n: 0-7)."]
    #[inline(always)]
    pub fn sdio_slc0_tohost_intvec(&mut self) -> crate::FieldWriter<'_, SLCINTVEC_TOHOST_SPEC, 8> {
        <crate::FieldWriter<'_, SLCINTVEC_TOHOST_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 16:23 - The interrupt set bit of SLCHOST_SLC1_TOHOST_BITn_INT (n: 0-7)."]
    #[inline(always)]
    pub fn sdio_slc1_tohost_intvec(&mut self) -> crate::FieldWriter<'_, SLCINTVEC_TOHOST_SPEC, 8> {
        <crate::FieldWriter<'_, SLCINTVEC_TOHOST_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`SLCINTVEC_TOHOST` register"]
pub struct SLCINTVEC_TOHOST_SPEC;
unsafe impl crate::RegisterSpec for SLCINTVEC_TOHOST_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
