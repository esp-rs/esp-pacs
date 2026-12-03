#[doc = "Register `EVT_ST10_CLR` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to clear PDMA_AHB_evt_out_fifo_full_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to clear PDMA_AHB_evt_out_fifo_full_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch2_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to clear PDMA_AHB_evt_out_fifo_full_ch3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch3_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to clear PDMA_AHB_evt_out_fifo_full_ch4 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_ahb_evt_out_fifo_full_ch4_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to clear LP_PDMA_AHB_evt_in_done_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_done_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to clear LP_PDMA_AHB_evt_in_done_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_done_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to clear LP_PDMA_AHB_evt_in_suc_eof_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_suc_eof_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to clear LP_PDMA_AHB_evt_in_suc_eof_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_suc_eof_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to clear LP_PDMA_AHB_evt_in_fifo_empty_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_empty_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to clear LP_PDMA_AHB_evt_in_fifo_empty_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_empty_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to clear LP_PDMA_AHB_evt_in_fifo_full_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_full_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to clear LP_PDMA_AHB_evt_in_fifo_full_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_in_fifo_full_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to clear LP_PDMA_AHB_evt_out_done_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_done_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to clear LP_PDMA_AHB_evt_out_done_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_done_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether or not to clear LP_PDMA_AHB_evt_out_eof_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_eof_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures whether or not to clear LP_PDMA_AHB_evt_out_eof_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_eof_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Configures whether or not to clear LP_PDMA_AHB_evt_out_total_eof_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_total_eof_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to clear LP_PDMA_AHB_evt_out_total_eof_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_total_eof_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Configures whether or not to clear LP_PDMA_AHB_evt_out_fifo_empty_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_empty_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures whether or not to clear LP_PDMA_AHB_evt_out_fifo_empty_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_empty_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether or not to clear LP_PDMA_AHB_evt_out_fifo_full_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_full_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether or not to clear LP_PDMA_AHB_evt_out_fifo_full_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn lp_pdma_ahb_evt_out_fifo_full_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures whether or not to clear PDMA_AXI_evt_in_done_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_done_ch0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Configures whether or not to clear PDMA_AXI_evt_in_done_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_done_ch1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Configures whether or not to clear PDMA_AXI_evt_in_done_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_done_ch2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Configures whether or not to clear PDMA_AXI_evt_in_suc_eof_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_suc_eof_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Configures whether or not to clear PDMA_AXI_evt_in_suc_eof_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_suc_eof_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configures whether or not to clear PDMA_AXI_evt_in_suc_eof_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_suc_eof_ch2_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether or not to clear PDMA_AXI_evt_in_fifo_empty_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_empty_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether or not to clear PDMA_AXI_evt_in_fifo_empty_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_empty_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures whether or not to clear PDMA_AXI_evt_in_fifo_empty_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_empty_ch2_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether or not to clear PDMA_AXI_evt_in_fifo_full_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_evt_in_fifo_full_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST10_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST10_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`EVT_ST10_CLR` register"]
pub struct EVT_ST10_CLR_SPEC;
unsafe impl crate::RegisterSpec for EVT_ST10_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
