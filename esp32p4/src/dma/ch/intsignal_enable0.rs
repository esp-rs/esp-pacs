#[doc = "Register `INTSIGNAL_ENABLE0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTSIGNAL_ENABLE0` writer"]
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
    pub fn ch1_enable_block_tfr_done_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ch1_enable_dma_tfr_done_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch1_enable_src_transcomp_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn ch1_enable_dst_transcomp_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn ch1_enable_src_dec_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn ch1_enable_dst_dec_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn ch1_enable_src_slv_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn ch1_enable_dst_slv_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn ch1_enable_lli_rd_dec_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn ch1_enable_lli_wr_dec_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn ch1_enable_lli_rd_slv_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn ch1_enable_lli_wr_slv_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn ch1_enable_shadowreg_or_lli_invalid_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_multiblktype_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_dec_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_wr2ro_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_rd2rwo_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_wronchen_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_shadowreg_wron_valid_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_wronhold_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 25 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_wrparity_err_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 27 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_lock_cleared_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_src_suspended_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_suspended_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_disabled_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_aborted_intsignal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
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
    pub fn ch1_enable_block_tfr_done_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ch1_enable_dma_tfr_done_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch1_enable_src_transcomp_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn ch1_enable_dst_transcomp_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn ch1_enable_src_dec_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn ch1_enable_dst_dec_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn ch1_enable_src_slv_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn ch1_enable_dst_slv_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn ch1_enable_lli_rd_dec_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn ch1_enable_lli_wr_dec_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn ch1_enable_lli_rd_slv_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn ch1_enable_lli_wr_slv_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn ch1_enable_shadowreg_or_lli_invalid_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_multiblktype_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_dec_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_wr2ro_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_rd2rwo_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_wronchen_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_shadowreg_wron_valid_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - NA"]
    #[inline(always)]
    pub fn ch1_enable_slvif_wronhold_err_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 27 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_lock_cleared_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_src_suspended_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_suspended_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_disabled_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - NA"]
    #[inline(always)]
    pub fn ch1_enable_ch_aborted_intsignal(
        &mut self,
    ) -> crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC> {
        <crate::BitWriter<'_, INTSIGNAL_ENABLE0_SPEC>>::new(self, 31)
    }
}
#[doc = "`INTSIGNAL_ENABLE0` register"]
pub struct INTSIGNAL_ENABLE0_SPEC;
unsafe impl crate::RegisterSpec for INTSIGNAL_ENABLE0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xfa3f_7ffb;
}
