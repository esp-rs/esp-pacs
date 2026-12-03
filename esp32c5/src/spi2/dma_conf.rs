#[doc = "Register `DMA_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_CONF` writer"]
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
    #[doc = "Bit 0 - Represents whether or not the DMA TX FIFO is ready for sending data.\\\\ 0: Ready\\\\ 1: Not ready\\\\"]
    #[inline(always)]
    pub fn dma_outfifo_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents whether or not the DMA RX FIFO is ready for receiving data.\\\\ 0: Ready\\\\ 1: Not ready\\\\"]
    #[inline(always)]
    pub fn dma_infifo_full(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 18 - Configures whether or not to enable DMA-controlled segmented transfer in slave half-duplex communication.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn dma_slv_seg_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - In slave segmented transfer, if the size of the DMA RX buffer is smaller than the size of the received data, \\\\1: the data in all the following Wr_DMA transactions will not be received\\\\ 0: the data in this Wr_DMA transaction will not be received, but in the following transactions,\\\\ - if the size of DMA RX buffer is not 0, the data in following Wr_DMA transactions will be received. - if the size of DMA RX buffer is 0, the data in following Wr_DMA transactions will not be received."]
    #[inline(always)]
    pub fn slv_rx_seg_trans_clr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - In slave segmented transfer, if the size of the DMA TX buffer is smaller than the size of the transmitted data,\\\\ 1: the data in the following transactions will not be updated, i.e. the old data is transmitted repeatedly.\\\\ 0: the data in this transaction will not be updated. But in the following transactions,\\\\ - if new data is filled in DMA TX FIFO, new data will be transmitted. - if no new data is filled in DMA TX FIFO, no new data will be transmitted."]
    #[inline(always)]
    pub fn slv_tx_seg_trans_clr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - 1: In a DAM-controlled transfer, if the bit number of transferred data is equal to (SPI_MS_DATA_BITLEN + 1), then GDMA_IN_SUC_EOF_CH\\it{n}_INT_RAW will be set by hardware. 0: GDMA_IN_SUC_EOF_CH\\it{n}_INT_RAW is set by SPI_TRANS_DONE_INT event in a single transfer, or by an SPI_DMA_SEG_TRANS_DONE_INT event in a segmented transfer."]
    #[inline(always)]
    pub fn rx_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 27 - Configures whether or not to enable DMA-controlled receive data transfer.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn dma_rx_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Configures whether or not to enable DMA-controlled send data transfer.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn dma_tx_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 18 - Configures whether or not to enable DMA-controlled segmented transfer in slave half-duplex communication.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn dma_slv_seg_trans_en(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - In slave segmented transfer, if the size of the DMA RX buffer is smaller than the size of the received data, \\\\1: the data in all the following Wr_DMA transactions will not be received\\\\ 0: the data in this Wr_DMA transaction will not be received, but in the following transactions,\\\\ - if the size of DMA RX buffer is not 0, the data in following Wr_DMA transactions will be received. - if the size of DMA RX buffer is 0, the data in following Wr_DMA transactions will not be received."]
    #[inline(always)]
    pub fn slv_rx_seg_trans_clr_en(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - In slave segmented transfer, if the size of the DMA TX buffer is smaller than the size of the transmitted data,\\\\ 1: the data in the following transactions will not be updated, i.e. the old data is transmitted repeatedly.\\\\ 0: the data in this transaction will not be updated. But in the following transactions,\\\\ - if new data is filled in DMA TX FIFO, new data will be transmitted. - if no new data is filled in DMA TX FIFO, no new data will be transmitted."]
    #[inline(always)]
    pub fn slv_tx_seg_trans_clr_en(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - 1: In a DAM-controlled transfer, if the bit number of transferred data is equal to (SPI_MS_DATA_BITLEN + 1), then GDMA_IN_SUC_EOF_CH\\it{n}_INT_RAW will be set by hardware. 0: GDMA_IN_SUC_EOF_CH\\it{n}_INT_RAW is set by SPI_TRANS_DONE_INT event in a single transfer, or by an SPI_DMA_SEG_TRANS_DONE_INT event in a segmented transfer."]
    #[inline(always)]
    pub fn rx_eof_en(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 27 - Configures whether or not to enable DMA-controlled receive data transfer.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn dma_rx_ena(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether or not to enable DMA-controlled send data transfer.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn dma_tx_ena(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether or not to reset spi_rx_afifo as shown in Figure <a href=\"fig:spi-master-data-flow-control\">link</a> and in Figure <a href=\"fig:spi-slave-data-flow-control\">link</a>.\\\\ 0: Not reset\\\\ 1: Reset\\\\ spi_rx_afifo is used to receive data in SPI master and slave transfer."]
    #[inline(always)]
    pub fn rx_afifo_rst(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures whether or not to reset buf_tx_afifo as shown in Figure <a href=\"fig:spi-master-data-flow-control\">link</a> and in Figure <a href=\"fig:spi-slave-data-flow-control\">link</a>.\\\\ 0: Not reset\\\\ 1: Reset\\\\ buf_tx_afifo is used to send data out in CPU-controlled master and slave transfer."]
    #[inline(always)]
    pub fn buf_afifo_rst(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether or not to reset dma_tx_afifo as shown in Figure <a href=\"fig:spi-master-data-flow-control\">link</a> and in Figure <a href=\"fig:spi-slave-data-flow-control\">link</a>.\\\\ 0: Not reset\\\\ 1: Reset\\\\ dma_tx_afifo is used to send data out in DMA-controlled slave transfer."]
    #[inline(always)]
    pub fn dma_afifo_rst(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`DMA_CONF` register"]
pub struct DMA_CONF_SPEC;
unsafe impl crate::RegisterSpec for DMA_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
