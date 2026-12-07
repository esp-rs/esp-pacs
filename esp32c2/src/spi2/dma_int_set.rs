#[doc = "Register `DMA_INT_SET` writer"]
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
    #[doc = "Bit 0 - The software set bit for SPI_DMA_INFIFO_FULL_ERR_INT interrupt."]
    #[inline(always)]
    pub fn dma_infifo_full_err_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The software set bit for SPI_DMA_OUTFIFO_EMPTY_ERR_INT interrupt."]
    #[inline(always)]
    pub fn dma_outfifo_empty_err_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The software set bit for SPI slave Ex_QPI interrupt."]
    #[inline(always)]
    pub fn slv_ex_qpi_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The software set bit for SPI slave En_QPI interrupt."]
    #[inline(always)]
    pub fn slv_en_qpi_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The software set bit for SPI slave CMD7 interrupt."]
    #[inline(always)]
    pub fn slv_cmd7_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The software set bit for SPI slave CMD8 interrupt."]
    #[inline(always)]
    pub fn slv_cmd8_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The software set bit for SPI slave CMD9 interrupt."]
    #[inline(always)]
    pub fn slv_cmd9_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The software set bit for SPI slave CMDA interrupt."]
    #[inline(always)]
    pub fn slv_cmda_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The software set bit for SPI_SLV_RD_DMA_DONE_INT interrupt."]
    #[inline(always)]
    pub fn slv_rd_dma_done_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The software set bit for SPI_SLV_WR_DMA_DONE_INT interrupt."]
    #[inline(always)]
    pub fn slv_wr_dma_done_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The software set bit for SPI_SLV_RD_BUF_DONE_INT interrupt."]
    #[inline(always)]
    pub fn slv_rd_buf_done_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The software set bit for SPI_SLV_WR_BUF_DONE_INT interrupt."]
    #[inline(always)]
    pub fn slv_wr_buf_done_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - The software set bit for SPI_TRANS_DONE_INT interrupt."]
    #[inline(always)]
    pub fn trans_done_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - The software set bit for SPI_DMA_SEG_TRANS_DONE_INT interrupt."]
    #[inline(always)]
    pub fn dma_seg_trans_done_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - The software set bit for SPI_SEG_MAGIC_ERR_INT interrupt."]
    #[inline(always)]
    pub fn seg_magic_err_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - The software set bit for SPI_SLV_BUF_ADDR_ERR_INT interrupt."]
    #[inline(always)]
    pub fn slv_buf_addr_err_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - The software set bit for SPI_SLV_CMD_ERR_INT interrupt."]
    #[inline(always)]
    pub fn slv_cmd_err_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - The software set bit for SPI_MST_RX_AFIFO_WFULL_ERR_INT interrupt."]
    #[inline(always)]
    pub fn mst_rx_afifo_wfull_err_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - The software set bit for SPI_MST_TX_AFIFO_REMPTY_ERR_INT interrupt."]
    #[inline(always)]
    pub fn mst_tx_afifo_rempty_err_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - The software set bit for SPI_APP2_INT interrupt."]
    #[inline(always)]
    pub fn app2_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - The software set bit for SPI_APP1_INT interrupt."]
    #[inline(always)]
    pub fn app1_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 20)
    }
}
#[doc = "`DMA_INT_SET` register"]
pub struct DMA_INT_SET_SPEC;
unsafe impl crate::RegisterSpec for DMA_INT_SET_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
