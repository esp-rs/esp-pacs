#[doc = "Register `SLC0INT_CLR` writer"]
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
    #[doc = "Write 1 to clear interrupt SLC_FRHOST_BITn_INT (n: 0-7)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SDIO_SLC_FRHOST_BIT0_INT_CLR` field.</div>"]
    #[inline(always)]
    pub fn sdio_slc_frhost_bit_int_clr(&mut self, n: u8) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, n)
    }
    #[doc = "Bit 8 - Write 1 to clear interrupt SLC0_RX_CLRART_INT."]
    #[inline(always)]
    pub fn sdio_slc0_rx_clrart_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Write 1 to clear interrupt SLC0_TX_CLRART_INT."]
    #[inline(always)]
    pub fn sdio_slc0_tx_clrart_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Write 1 to clear interrupt SLC0_RX_UDF_INT."]
    #[inline(always)]
    pub fn sdio_slc0_rx_udf_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Write 1 to clear interrupt SLC0_TX_OVF_INT."]
    #[inline(always)]
    pub fn sdio_slc0_tx_ovf_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 14 - Write 1 to clear interrupt SLC0_TX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc0_tx_done_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Write 1 to clear interrupt SLC0_TX_SUC_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc0_tx_suc_eof_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Write 1 to clear interrupt SLC0_RX_DONE_INT."]
    #[inline(always)]
    pub fn sdio_slc0_rx_done_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Write 1 to clear interrupt SLC0_RX_EOF_INT."]
    #[inline(always)]
    pub fn sdio_slc0_rx_eof_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 19 - Write 1 to clear interrupt SLC0_TX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc0_tx_dscr_err_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Write 1 to clear interrupt SLC0_RX_DSCR_ERR_INT."]
    #[inline(always)]
    pub fn sdio_slc0_rx_dscr_err_int_clr(&mut self) -> crate::BitWriter<'_, SLC0INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC0INT_CLR_SPEC>>::new(self, 20)
    }
}
#[doc = "`SLC0INT_CLR` register"]
pub struct SLC0INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for SLC0INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
