#[doc = "Register `_0INT_ENA1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `_0INT_ENA1` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn frhost_bit0_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn frhost_bit1_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn frhost_bit2_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn frhost_bit3_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn frhost_bit4_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn frhost_bit5_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn frhost_bit6_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn frhost_bit7_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn slc0_rx_start_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn slc0_tx_start_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn slc0_rx_udf_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn slc0_tx_ovf_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn slc0_token0_1to0_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn slc0_token1_1to0_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn slc0_tx_done_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn slc0_tx_suc_eof_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slc0_rx_done_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn slc0_rx_eof_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn slc0_tohost_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn slc0_tx_dscr_err_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn slc0_rx_dscr_err_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn slc0_tx_dscr_empty_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn slc0_host_rd_ack_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn slc0_wr_retry_done_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn slc0_tx_err_eof_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn cmd_dtc_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn slc0_rx_quick_eof_int_ena1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn frhost_bit0_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn frhost_bit1_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn frhost_bit2_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn frhost_bit3_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn frhost_bit4_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn frhost_bit5_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn frhost_bit6_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn frhost_bit7_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn slc0_rx_start_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn slc0_tx_start_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn slc0_rx_udf_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn slc0_tx_ovf_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn slc0_token0_1to0_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn slc0_token1_1to0_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn slc0_tx_done_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn slc0_tx_suc_eof_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slc0_rx_done_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn slc0_rx_eof_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn slc0_tohost_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn slc0_tx_dscr_err_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn slc0_rx_dscr_err_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn slc0_tx_dscr_empty_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn slc0_host_rd_ack_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn slc0_wr_retry_done_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn slc0_tx_err_eof_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn cmd_dtc_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn slc0_rx_quick_eof_int_ena1(&mut self) -> crate::BitWriter<'_, _0INT_ENA1_SPEC> {
        <crate::BitWriter<'_, _0INT_ENA1_SPEC>>::new(self, 26)
    }
}
#[doc = "`_0INT_ENA1` register"]
pub struct _0INT_ENA1_SPEC;
unsafe impl crate::RegisterSpec for _0INT_ENA1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
