#[doc = "Register `INTCLEAR0` writer"]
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
    pub fn ch1_clear_block_tfr_done_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ch1_clear_dma_tfr_done_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch1_clear_src_transcomp_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn ch1_clear_dst_transcomp_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn ch1_clear_src_dec_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn ch1_clear_dst_dec_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn ch1_clear_src_slv_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn ch1_clear_dst_slv_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn ch1_clear_lli_rd_dec_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn ch1_clear_lli_wr_dec_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn ch1_clear_lli_rd_slv_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn ch1_clear_lli_wr_slv_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn ch1_clear_shadowreg_or_lli_invalid_err_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn ch1_clear_slvif_multiblktype_err_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn ch1_clear_slvif_dec_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn ch1_clear_slvif_wr2ro_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn ch1_clear_slvif_rd2rwo_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn ch1_clear_slvif_wronchen_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn ch1_clear_slvif_shadowreg_wron_valid_err_intstat(
        &mut self,
    ) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - NA"]
    #[inline(always)]
    pub fn ch1_clear_slvif_wronhold_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 25 - NA"]
    #[inline(always)]
    pub fn ch1_clear_slvif_wrparity_err_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 27 - NA"]
    #[inline(always)]
    pub fn ch1_clear_ch_lock_cleared_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - NA"]
    #[inline(always)]
    pub fn ch1_clear_ch_src_suspended_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - NA"]
    #[inline(always)]
    pub fn ch1_clear_ch_suspended_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - NA"]
    #[inline(always)]
    pub fn ch1_clear_ch_disabled_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - NA"]
    #[inline(always)]
    pub fn ch1_clear_ch_aborted_intstat(&mut self) -> crate::BitWriter<'_, INTCLEAR0_SPEC> {
        <crate::BitWriter<'_, INTCLEAR0_SPEC>>::new(self, 31)
    }
}
#[doc = "`INTCLEAR0` register"]
pub struct INTCLEAR0_SPEC;
unsafe impl crate::RegisterSpec for INTCLEAR0_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
