#[doc = "Register `COMMONREG_INTCLEAR0` writer"]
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
    pub fn clear_slvif_commonreg_dec_err_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn clear_slvif_commonreg_wr2ro_err_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn clear_slvif_commonreg_rd2wo_err_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn clear_slvif_commonreg_wronhold_err_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn clear_slvif_commonreg_wrparity_err_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn clear_slvif_undefinedreg_dec_err_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn clear_mxif1_rch0_eccprot_correrr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn clear_mxif1_rch0_eccprot_uncorrerr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn clear_mxif1_rch1_eccprot_correrr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn clear_mxif1_rch1_eccprot_uncorrerr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn clear_mxif1_bch_eccprot_correrr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn clear_mxif1_bch_eccprot_uncorrerr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn clear_mxif2_rch0_eccprot_correrr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn clear_mxif2_rch0_eccprot_uncorrerr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn clear_mxif2_rch1_eccprot_correrr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn clear_mxif2_rch1_eccprot_uncorrerr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn clear_mxif2_bch_eccprot_correrr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn clear_mxif2_bch_eccprot_uncorrerr_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTCLEAR0_SPEC>>::new(self, 20)
    }
}
#[doc = "`COMMONREG_INTCLEAR0` register"]
pub struct COMMONREG_INTCLEAR0_SPEC;
unsafe impl crate::RegisterSpec for COMMONREG_INTCLEAR0_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
