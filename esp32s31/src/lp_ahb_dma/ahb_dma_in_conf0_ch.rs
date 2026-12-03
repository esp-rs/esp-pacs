#[doc = "Register `AHB_DMA_IN_CONF0_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_IN_CONF0_CH%s` writer"]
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
    #[doc = "Bit 0 - Write 1 and then 0 to reset AHB_DMA channel 0 RX FSM and RX FIFO pointer."]
    #[inline(always)]
    pub fn ahb_dma_in_rst_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_in_loop_test_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether to enable INCR burst transfer for RX channel %s to read descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_indscr_burst_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to enable memory-to-memory data transfer.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_mem_trans_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether to enable ETM control for RX channel%s.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_in_etm_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - Configures max burst size for Rx channel%s.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn ahb_dma_in_data_burst_mode_sel_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 and then 0 to reset AHB_DMA channel 0 RX FSM and RX FIFO pointer."]
    #[inline(always)]
    pub fn ahb_dma_in_rst_ch(&mut self) -> crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_in_loop_test_ch(&mut self) -> crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether to enable INCR burst transfer for RX channel %s to read descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_indscr_burst_en_ch(&mut self) -> crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - Configures whether to enable memory-to-memory data transfer.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_mem_trans_en_ch(&mut self) -> crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether to enable ETM control for RX channel%s.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_in_etm_en_ch(&mut self) -> crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:7 - Configures max burst size for Rx channel%s.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn ahb_dma_in_data_burst_mode_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC, 2> {
        <crate::FieldWriter<'_, AHB_DMA_IN_CONF0_CH_SPEC, 2>>::new(self, 6)
    }
}
#[doc = "`AHB_DMA_IN_CONF0_CH%s` register"]
pub struct AHB_DMA_IN_CONF0_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_IN_CONF0_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
