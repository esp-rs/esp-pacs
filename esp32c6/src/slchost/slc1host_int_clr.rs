#[doc = "Register `SLC1HOST_INT_CLR` writer"]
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
    #[doc = "Bit 0 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_tohost_bit0_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_tohost_bit1_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_tohost_bit2_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_tohost_bit3_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_tohost_bit4_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_tohost_bit5_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_tohost_bit6_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_tohost_bit7_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_token0_1to0_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_token1_1to0_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_token0_0to1_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_token1_0to1_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - *******Description***********"]
    #[inline(always)]
    pub fn slc1host_rx_sof_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - *******Description***********"]
    #[inline(always)]
    pub fn slc1host_rx_eof_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - *******Description***********"]
    #[inline(always)]
    pub fn slc1host_rx_start_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - *******Description***********"]
    #[inline(always)]
    pub fn slc1host_tx_start_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_rx_udf_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_tx_ovf_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_rx_pf_valid_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_ext_bit0_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_ext_bit1_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_ext_bit2_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_ext_bit3_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_wifi_rx_new_packet_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_host_rd_retry_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - *******Description***********"]
    #[inline(always)]
    pub fn slc1_bt_rx_new_packet_int_clr(&mut self) -> crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SLC1HOST_INT_CLR_SPEC>>::new(self, 25)
    }
}
#[doc = "`SLC1HOST_INT_CLR` register"]
pub struct SLC1HOST_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for SLC1HOST_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
