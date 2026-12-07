#[doc = "Register `TASK_ST6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TASK_ST6` writer"]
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
    #[doc = "Bit 0 - Represents PDMA_AXI_task_in_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_task_in_start_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents PDMA_AXI_task_out_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_task_out_start_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents PDMA_AXI_task_out_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_task_out_start_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents PDMA_AXI_task_out_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_task_out_start_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents PMU_task_sleep_req trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pmu_task_sleep_req_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents DMA2D_task_in_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_in_start_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents DMA2D_task_in_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_in_start_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents DMA2D_task_in_dscr_ready_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_in_dscr_ready_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents DMA2D_task_in_dscr_ready_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_in_dscr_ready_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents DMA2D_task_out_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_start_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents DMA2D_task_out_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_start_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents DMA2D_task_out_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_start_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents DMA2D_task_out_dscr_ready_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_dscr_ready_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents DMA2D_task_out_dscr_ready_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_dscr_ready_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents DMA2D_task_out_dscr_ready_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_dscr_ready_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Represents PDMA_AXI_task_in_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_task_in_start_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Represents PDMA_AXI_task_out_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_task_out_start_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Represents PDMA_AXI_task_out_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_task_out_start_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Represents PDMA_AXI_task_out_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pdma_axi_task_out_start_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Represents PMU_task_sleep_req trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pmu_task_sleep_req_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Represents DMA2D_task_in_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_in_start_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Represents DMA2D_task_in_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_in_start_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Represents DMA2D_task_in_dscr_ready_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_in_dscr_ready_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Represents DMA2D_task_in_dscr_ready_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_in_dscr_ready_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Represents DMA2D_task_out_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_start_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Represents DMA2D_task_out_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_start_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Represents DMA2D_task_out_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_start_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Represents DMA2D_task_out_dscr_ready_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_dscr_ready_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Represents DMA2D_task_out_dscr_ready_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_dscr_ready_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Represents DMA2D_task_out_dscr_ready_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn dma2d_task_out_dscr_ready_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST6_SPEC> {
        <crate::BitWriter<'_, TASK_ST6_SPEC>>::new(self, 14)
    }
}
#[doc = "`TASK_ST6` register"]
pub struct TASK_ST6_SPEC;
unsafe impl crate::RegisterSpec for TASK_ST6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
