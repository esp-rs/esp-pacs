#[doc = "Register `DMA_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_INT_RAW` writer"]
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
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn slv_rd_buf_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn slv_wr_buf_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn trans_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn spi_wakeup_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn slv_buf_addr_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slv_cmd_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn mst_rx_afifo_wfull_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn mst_tx_afifo_rempty_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn app2_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn app1_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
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
    pub fn slv_rd_buf_done_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn slv_wr_buf_done_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn trans_done_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn spi_wakeup_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn slv_buf_addr_err_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slv_cmd_err_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn mst_rx_afifo_wfull_err_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn mst_tx_afifo_rempty_err_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn app2_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn app1_int_raw(&mut self) -> crate::BitWriter<'_, DMA_INT_RAW_SPEC> {
        <crate::BitWriter<'_, DMA_INT_RAW_SPEC>>::new(self, 20)
    }
}
#[doc = "`DMA_INT_RAW` register"]
pub struct DMA_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for DMA_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
