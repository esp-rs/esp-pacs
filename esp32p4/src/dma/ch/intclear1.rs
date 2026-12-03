#[doc = "Register `INTCLEAR1` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_clear_ecc_prot_chmem_correrr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, INTCLEAR1_SPEC> {
        <crate::BitWriter<'_, INTCLEAR1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ch1_clear_ecc_prot_chmem_uncorrerr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, INTCLEAR1_SPEC> {
        <crate::BitWriter<'_, INTCLEAR1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn ch1_clear_ecc_prot_uidmem_correrr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, INTCLEAR1_SPEC> {
        <crate::BitWriter<'_, INTCLEAR1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch1_clear_ecc_prot_uidmem_uncorrerr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, INTCLEAR1_SPEC> {
        <crate::BitWriter<'_, INTCLEAR1_SPEC>>::new(self, 3)
    }
}
#[doc = "`INTCLEAR1` register"]
pub struct INTCLEAR1_SPEC;
unsafe impl crate::RegisterSpec for INTCLEAR1_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
