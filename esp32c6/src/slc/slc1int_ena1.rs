#[doc = "Register `SLC1INT_ENA1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLC1INT_ENA1` writer"]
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
    #[doc = "Write 1 to enable interrupt SLC_FRHOST_BITn_INT (n: 0-7)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SDIO_SLC_FRHOST_BIT0_INT_ENA1` field.</div>"]
    #[inline(always)]
    pub fn sdio_slc_frhost_bit_int_ena1(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Write 1 to enable interrupt SLC_FRHOST_BITn_INT (n: 0-7)."]
    #[inline(always)]
    pub fn sdio_slc_frhost_bit_int_ena1_iter(
        &self,
    ) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 8)
    }
    #[doc = "Bit 8 - Write 1 to enable interrupt SLC1_RX_ENAART_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_enaart_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Write 1 to enable interrupt SLC1_TX_ENAART_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_enaart_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Write 1 to enable interrupt SLC1_RX_UDF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_udf_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Write 1 to enable interrupt SLC1_TX_OVF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_ovf_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 14 - Write 1 to enable interrupt SLC1_TX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_done_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Write 1 to enable interrupt SLC1_TX_SUC_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_suc_eof_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Write 1 to enable interrupt SLC1_RX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_done_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Write 1 to enable interrupt SLC1_RX_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_eof_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 19 - Write 1 to enable interrupt SLC1_TX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_dscr_err_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Write 1 to enable interrupt SLC1_RX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_dscr_err_int_ena1(&self) -> crate::BitReader {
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
    #[doc = "Write 1 to enable interrupt SLC_FRHOST_BITn_INT (n: 0-7)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SDIO_SLC_FRHOST_BIT0_INT_ENA1` field.</div>"]
    #[inline(always)]
    pub fn sdio_slc_frhost_bit_int_ena1(
        &mut self,
        n: u8,
    ) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, n)
    }
    #[doc = "Bit 8 - Write 1 to enable interrupt SLC1_RX_ENAART_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_enaart_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Write 1 to enable interrupt SLC1_TX_ENAART_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_enaart_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Write 1 to enable interrupt SLC1_RX_UDF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_udf_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Write 1 to enable interrupt SLC1_TX_OVF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_ovf_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 14 - Write 1 to enable interrupt SLC1_TX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_done_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Write 1 to enable interrupt SLC1_TX_SUC_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_suc_eof_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Write 1 to enable interrupt SLC1_RX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_done_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Write 1 to enable interrupt SLC1_RX_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_eof_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 19 - Write 1 to enable interrupt SLC1_TX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc1_tx_dscr_err_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Write 1 to enable interrupt SLC1_RX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc1_rx_dscr_err_int_ena1(&mut self) -> crate::BitWriter<'_, SLC1INT_ENA1_SPEC> {
        <crate::BitWriter<'_, SLC1INT_ENA1_SPEC>>::new(self, 20)
    }
}
#[doc = "`SLC1INT_ENA1` register"]
pub struct SLC1INT_ENA1_SPEC;
unsafe impl crate::RegisterSpec for SLC1INT_ENA1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
