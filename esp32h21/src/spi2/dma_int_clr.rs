#[doc = "Register `DMA_INT_CLR` writer"]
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
    #[doc = "Bit 0 - Write 1 to clear SPI_DMA_INFIFO_FULL_ERR_INT interrupt."]
    #[inline(always)]
    pub fn dma_infifo_full_err(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to clear SPI_DMA_OUTFIFO_EMPTY_ERR_INT interrupt."]
    #[inline(always)]
    pub fn dma_outfifo_empty_err(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to clear SPI_SLV_EX_QPI_INT interrupt."]
    #[inline(always)]
    pub fn slv_ex_qpi(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to clear SPI_SLV_EN_QPI_INT interrupt."]
    #[inline(always)]
    pub fn slv_en_qpi(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to clear SPI_SLV_CMD7_INT interrupt."]
    #[inline(always)]
    pub fn slv_cmd7(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Write 1 to clear SPI_SLV_CMD8_INT interrupt."]
    #[inline(always)]
    pub fn slv_cmd8(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Write 1 to clear SPI_SLV_CMD9_INT interrupt."]
    #[inline(always)]
    pub fn slv_cmd9(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Write 1 to clear SPI_SLV_CMDA_INT interrupt."]
    #[inline(always)]
    pub fn slv_cmda(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Write 1 to clear SPI_SLV_RD_DMA_DONE_INT interrupt."]
    #[inline(always)]
    pub fn slv_rd_dma_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Write 1 to clear SPI_SLV_WR_DMA_DONE_INT interrupt."]
    #[inline(always)]
    pub fn slv_wr_dma_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Write 1 to clear SPI_SLV_RD_BUF_DONE_INT interrupt."]
    #[inline(always)]
    pub fn slv_rd_buf_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Write 1 to clear SPI_SLV_WR_BUF_DONE_INT interrupt."]
    #[inline(always)]
    pub fn slv_wr_buf_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Write 1 to clear SPI_TRANS_DONE_INT interrupt."]
    #[inline(always)]
    pub fn trans_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Write 1 to clear SPI_DMA_SEG_TRANS_DONE_INT interrupt."]
    #[inline(always)]
    pub fn dma_seg_trans_done(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Write 1 to clear SPI_SEG_MAGIC_ERR_INT interrupt."]
    #[inline(always)]
    pub fn seg_magic_err(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - The clear bit for SPI_SLV_BUF_ADDR_ERR_INT interrupt."]
    #[inline(always)]
    pub fn slv_buf_addr_err(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Write 1 to clear SPI_SLV_CMD_ERR_INT interrupt."]
    #[inline(always)]
    pub fn slv_cmd_err(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Write 1 to clear SPI_MST_RX_AFIFO_WFULL_ERR_INT interrupt."]
    #[inline(always)]
    pub fn mst_rx_afifo_wfull_err(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Write 1 to clear SPI_MST_TX_AFIFO_REMPTY_ERR_INT interrupt."]
    #[inline(always)]
    pub fn mst_tx_afifo_rempty_err(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Write 1 to clear SPI_APP2_INT interrupt."]
    #[inline(always)]
    pub fn app2(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Write 1 to clear SPI_APP1_INT interrupt."]
    #[inline(always)]
    pub fn app1(&mut self) -> crate::BitWriter1C<'_, DMA_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, DMA_INT_CLR_SPEC>>::new(self, 20)
    }
}
#[doc = "`DMA_INT_CLR` register"]
pub struct DMA_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for DMA_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x001f_ffff;
}
