#[doc = "Register `SLC1HOST_FUNC1_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLC1HOST_FUNC1_INT_ENA` writer"]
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
    #[doc = "Bit 0 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit0_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit1_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit2_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit3_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit4_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit5_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit6_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit7_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_token0_1to0_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_token1_1to0_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_token0_0to1_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_token1_0to1_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1host_rx_sof_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1host_rx_eof_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1host_rx_start_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1host_tx_start_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_rx_udf_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tx_ovf_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_rx_pf_valid_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_ext_bit0_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_ext_bit1_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_ext_bit2_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_ext_bit3_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_wifi_rx_new_packet_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_host_rd_retry_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_bt_rx_new_packet_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit0_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit1_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit2_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit3_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit4_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit5_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit6_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tohost_bit7_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_token0_1to0_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_token1_1to0_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_token0_0to1_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_token1_0to1_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1host_rx_sof_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1host_rx_eof_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1host_rx_start_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1host_tx_start_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_rx_udf_int_ena(&mut self) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_tx_ovf_int_ena(&mut self) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_rx_pf_valid_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_ext_bit0_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_ext_bit1_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_ext_bit2_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_ext_bit3_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_wifi_rx_new_packet_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_host_rd_retry_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - *******Description***********"]
    #[inline(always)]
    pub fn fn1_slc1_bt_rx_new_packet_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_FUNC1_INT_ENA_SPEC>>::new(self, 25)
    }
}
#[doc = "`SLC1HOST_FUNC1_INT_ENA` register"]
pub struct SLC1HOST_FUNC1_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for SLC1HOST_FUNC1_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
