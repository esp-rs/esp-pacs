#[doc = "Register `SLC1INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLC1INT_RAW` writer"]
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
    #[doc = "The raw interrupt status of SLC_FRHOST_BITn_INT (n: 0-7)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SDIO_SLC_FRHOST_BIT0_INT_RAW` field.</div>"]
    #[inline(always)]
    pub fn sdio_slc_frhost_bit_int_raw(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The raw interrupt status of SLC_FRHOST_BITn_INT (n: 0-7)."]
    #[inline(always)]
    pub fn sdio_slc_frhost_bit_int_raw_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 8)
    }
    #[doc = "Bit 8 - The raw interrupt status of SLC1_RX_START_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_start_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The raw interrupt status of SLC1_TX_START_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_start_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - The raw interrupt status of SLC1_RX_UDF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_udf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The raw interrupt status of SLC1_TX_OVF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_ovf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 14 - The raw interrupt status of SLC1_TX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - The raw interrupt status of SLC1_TX_SUC_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_suc_eof_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - The raw interrupt status of SLC1_RX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - The raw interrupt status of SLC1_RX_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_eof_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 19 - The raw interrupt status of SLC1_TX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_dscr_err_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - The raw interrupt status of SLC1_RX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_dscr_err_int_raw(&self) -> crate::BitReader {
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
    #[doc = "The raw interrupt status of SLC_FRHOST_BITn_INT (n: 0-7)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SDIO_SLC_FRHOST_BIT0_INT_RAW` field.</div>"]
    #[inline(always)]
    pub fn sdio_slc_frhost_bit_int_raw(&mut self, n: u8) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, n)
    }
    #[doc = "Bit 8 - The raw interrupt status of SLC1_RX_START_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_start_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The raw interrupt status of SLC1_TX_START_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_start_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The raw interrupt status of SLC1_RX_UDF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_udf_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The raw interrupt status of SLC1_TX_OVF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_ovf_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 14 - The raw interrupt status of SLC1_TX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_done_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - The raw interrupt status of SLC1_TX_SUC_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_suc_eof_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - The raw interrupt status of SLC1_RX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_done_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - The raw interrupt status of SLC1_RX_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_eof_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 19 - The raw interrupt status of SLC1_TX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_dscr_err_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - The raw interrupt status of SLC1_RX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_dscr_err_int_raw(&mut self) -> crate::BitWriter<'_, SLC1INT_RAW_SPEC> {
        <crate::BitWriter<'_, SLC1INT_RAW_SPEC>>::new(self, 20)
    }
}
#[doc = "`SLC1INT_RAW` register"]
pub struct SLC1INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for SLC1INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
