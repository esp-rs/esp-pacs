#[doc = "Register `EVT_ST10` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EVT_ST10` writer"]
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
    #[doc = "Bit 0 - Represents PDMA_AHB_evt_out_fifo_full_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents PDMA_AHB_evt_out_fifo_full_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents PDMA_AHB_evt_out_fifo_full_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents PDMA_AHB_evt_out_fifo_full_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents LP_PDMA_AHB_evt_in_done_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_done_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents LP_PDMA_AHB_evt_in_done_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_done_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents LP_PDMA_AHB_evt_in_suc_eof_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_suc_eof_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents LP_PDMA_AHB_evt_in_suc_eof_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_suc_eof_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents LP_PDMA_AHB_evt_in_fifo_empty_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_empty_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents LP_PDMA_AHB_evt_in_fifo_empty_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_empty_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents LP_PDMA_AHB_evt_in_fifo_full_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_full_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents LP_PDMA_AHB_evt_in_fifo_full_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_full_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents LP_PDMA_AHB_evt_out_done_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_done_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents LP_PDMA_AHB_evt_out_done_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_done_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents LP_PDMA_AHB_evt_out_eof_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_eof_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents LP_PDMA_AHB_evt_out_eof_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_eof_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Represents LP_PDMA_AHB_evt_out_total_eof_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_total_eof_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents LP_PDMA_AHB_evt_out_total_eof_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_total_eof_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Represents LP_PDMA_AHB_evt_out_fifo_empty_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_empty_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Represents LP_PDMA_AHB_evt_out_fifo_empty_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_empty_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents LP_PDMA_AHB_evt_out_fifo_full_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_full_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Represents LP_PDMA_AHB_evt_out_fifo_full_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_full_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Represents PDMA_AXI_evt_in_done_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_done_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Represents PDMA_AXI_evt_in_done_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_done_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Represents PDMA_AXI_evt_in_done_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_done_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Represents PDMA_AXI_evt_in_suc_eof_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_suc_eof_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Represents PDMA_AXI_evt_in_suc_eof_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_suc_eof_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Represents PDMA_AXI_evt_in_suc_eof_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_suc_eof_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Represents PDMA_AXI_evt_in_fifo_empty_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_empty_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Represents PDMA_AXI_evt_in_fifo_empty_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_empty_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Represents PDMA_AXI_evt_in_fifo_empty_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_empty_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Represents PDMA_AXI_evt_in_fifo_full_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_full_ch0_st(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Represents PDMA_AHB_evt_out_fifo_full_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Represents PDMA_AHB_evt_out_fifo_full_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch2_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Represents PDMA_AHB_evt_out_fifo_full_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch3_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Represents PDMA_AHB_evt_out_fifo_full_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch4_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Represents LP_PDMA_AHB_evt_in_done_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_done_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Represents LP_PDMA_AHB_evt_in_done_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_done_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Represents LP_PDMA_AHB_evt_in_suc_eof_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_suc_eof_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Represents LP_PDMA_AHB_evt_in_suc_eof_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_suc_eof_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Represents LP_PDMA_AHB_evt_in_fifo_empty_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_empty_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Represents LP_PDMA_AHB_evt_in_fifo_empty_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_empty_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Represents LP_PDMA_AHB_evt_in_fifo_full_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_full_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Represents LP_PDMA_AHB_evt_in_fifo_full_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_full_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Represents LP_PDMA_AHB_evt_out_done_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_done_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Represents LP_PDMA_AHB_evt_out_done_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_done_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Represents LP_PDMA_AHB_evt_out_eof_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_eof_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Represents LP_PDMA_AHB_evt_out_eof_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_eof_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Represents LP_PDMA_AHB_evt_out_total_eof_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_total_eof_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Represents LP_PDMA_AHB_evt_out_total_eof_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_total_eof_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Represents LP_PDMA_AHB_evt_out_fifo_empty_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_empty_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Represents LP_PDMA_AHB_evt_out_fifo_empty_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_empty_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Represents LP_PDMA_AHB_evt_out_fifo_full_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_full_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Represents LP_PDMA_AHB_evt_out_fifo_full_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_full_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Represents PDMA_AXI_evt_in_done_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_done_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Represents PDMA_AXI_evt_in_done_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_done_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Represents PDMA_AXI_evt_in_done_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_done_ch2_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Represents PDMA_AXI_evt_in_suc_eof_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_suc_eof_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Represents PDMA_AXI_evt_in_suc_eof_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_suc_eof_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Represents PDMA_AXI_evt_in_suc_eof_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_suc_eof_ch2_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Represents PDMA_AXI_evt_in_fifo_empty_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_empty_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Represents PDMA_AXI_evt_in_fifo_empty_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_empty_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Represents PDMA_AXI_evt_in_fifo_empty_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_empty_ch2_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Represents PDMA_AXI_evt_in_fifo_full_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_full_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST10_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_SPEC>>::new(self, 31)
    }
}
#[doc = "`EVT_ST10` register"]
pub struct EVT_ST10_SPEC;
unsafe impl crate::RegisterSpec for EVT_ST10_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
