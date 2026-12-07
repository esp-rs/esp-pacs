#[doc = "Register `COMMONREG_INTSIGNAL_ENABLE0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COMMONREG_INTSIGNAL_ENABLE0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn enable_slvif_commonreg_dec_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn enable_slvif_commonreg_wr2ro_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn enable_slvif_commonreg_rd2wo_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn enable_slvif_commonreg_wronhold_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn enable_slvif_commonreg_wrparity_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn enable_slvif_undefinedreg_dec_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn enable_mxif1_rch0_eccprot_correrr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn enable_mxif1_rch0_eccprot_uncorrerr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn enable_mxif1_rch1_eccprot_correrr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn enable_mxif1_rch1_eccprot_uncorrerr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn enable_mxif1_bch_eccprot_correrr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn enable_mxif1_bch_eccprot_uncorrerr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn enable_mxif2_rch0_eccprot_correrr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn enable_mxif2_rch0_eccprot_uncorrerr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn enable_mxif2_rch1_eccprot_correrr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn enable_mxif2_rch1_eccprot_uncorrerr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn enable_mxif2_bch_eccprot_correrr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn enable_mxif2_bch_eccprot_uncorrerr_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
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
    pub fn enable_slvif_commonreg_dec_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn enable_slvif_commonreg_wr2ro_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn enable_slvif_commonreg_rd2wo_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn enable_slvif_commonreg_wronhold_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn enable_slvif_undefinedreg_dec_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, COMMONREG_INTSIGNAL_ENABLE0_SPEC>>::new(self, 8)
    }
}
#[doc = "`COMMONREG_INTSIGNAL_ENABLE0` register"]
pub struct COMMONREG_INTSIGNAL_ENABLE0_SPEC;
unsafe impl crate::RegisterSpec for COMMONREG_INTSIGNAL_ENABLE0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x001f_ff8f;
}
