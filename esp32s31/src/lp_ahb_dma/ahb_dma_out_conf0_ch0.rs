#[doc = "Register `AHB_DMA_OUT_CONF0_CH0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_OUT_CONF0_CH0` writer"]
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
    #[doc = "Bit 0 - Configures the reset state of AHB_DMA channel 0 TX FSM and TX FIFO pointer.\\\\0: Release reset\\\\1: Reset\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_rst_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_out_loop_test_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether to enable automatic outlink write-back when all the data in TX FIFO has been transmitted.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_auto_wrback_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures when to generate EOF flag.\\\\0: EOF flag for TX channel 0 is generated when data to be transmitted has been pushed into FIFO in AHB_DMA.\\\\ 1: EOF flag for TX channel 0 is generated when data to be transmitted has been popped from FIFO in AHB_DMA.\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_eof_mode_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to enable INCR burst transfer for TX channel 0 reading descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_outdscr_burst_en_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether to enable ETM control for TX channel 0.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_etm_en_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Configures max burst size for TX channel0.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_data_burst_mode_sel_ch0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the reset state of AHB_DMA channel 0 TX FSM and TX FIFO pointer.\\\\0: Release reset\\\\1: Reset\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_rst_ch0(&mut self) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_out_loop_test_ch0(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether to enable automatic outlink write-back when all the data in TX FIFO has been transmitted.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_auto_wrback_ch0(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures when to generate EOF flag.\\\\0: EOF flag for TX channel 0 is generated when data to be transmitted has been pushed into FIFO in AHB_DMA.\\\\ 1: EOF flag for TX channel 0 is generated when data to be transmitted has been popped from FIFO in AHB_DMA.\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_eof_mode_ch0(&mut self) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether to enable INCR burst transfer for TX channel 0 reading descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_outdscr_burst_en_ch0(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6 - Configures whether to enable ETM control for TX channel 0.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_etm_en_ch0(&mut self) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Configures max burst size for TX channel0.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_data_burst_mode_sel_ch0(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC, 2> {
        <crate::FieldWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC, 2>>::new(self, 8)
    }
}
#[doc = "`AHB_DMA_OUT_CONF0_CH0` register"]
pub struct AHB_DMA_OUT_CONF0_CH0_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_OUT_CONF0_CH0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
