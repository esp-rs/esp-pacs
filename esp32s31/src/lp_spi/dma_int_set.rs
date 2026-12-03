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
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn lp_spi_slv_rd_buf_done_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn lp_spi_slv_wr_buf_done_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn lp_spi_trans_done_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn lp_spi_slv_buf_addr_err_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn lp_spi_slv_cmd_err_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn lp_spi_mst_rx_afifo_wfull_err_int_set(
        &mut self,
    ) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn lp_spi_mst_tx_afifo_rempty_err_int_set(
        &mut self,
    ) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn lp_spi_app2_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
        <crate::BitWriter<'_, DMA_INT_SET_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn lp_spi_app1_int_set(&mut self) -> crate::BitWriter<'_, DMA_INT_SET_SPEC> {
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
