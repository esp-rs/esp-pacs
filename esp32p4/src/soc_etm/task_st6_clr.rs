#[doc = "Register `TASK_ST6_CLR` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to clear PDMA_AXI_task_in_start_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_task_in_start_ch2_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to clear PDMA_AXI_task_out_start_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_task_out_start_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to clear PDMA_AXI_task_out_start_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_task_out_start_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to clear PDMA_AXI_task_out_start_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pdma_axi_task_out_start_ch2_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to clear PMU_task_sleep_req trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pmu_task_sleep_req_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to clear DMA2D_task_in_start_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_in_start_ch0_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to clear DMA2D_task_in_start_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_in_start_ch1_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to clear DMA2D_task_in_dscr_ready_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_in_dscr_ready_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to clear DMA2D_task_in_dscr_ready_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_in_dscr_ready_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to clear DMA2D_task_out_start_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_out_start_ch0_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to clear DMA2D_task_out_start_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_out_start_ch1_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to clear DMA2D_task_out_start_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_out_start_ch2_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to clear DMA2D_task_out_dscr_ready_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_out_dscr_ready_ch0_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to clear DMA2D_task_out_dscr_ready_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_out_dscr_ready_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether or not to clear DMA2D_task_out_dscr_ready_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_task_out_dscr_ready_ch2_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, TASK_ST6_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_CLR_SPEC>>::new(self, 14)
    }
}
#[doc = "`TASK_ST6_CLR` register"]
pub struct TASK_ST6_CLR_SPEC;
unsafe impl crate::RegisterSpec for TASK_ST6_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
