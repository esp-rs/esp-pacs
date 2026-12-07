#[doc = "Register `INT_CLR` writer"]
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
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn slv_st_end(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn mst_st_end(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn ecc_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pms_reject(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn axi_raddr_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn axi_wr_flash_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn axi_waddr_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn xts_fault_detected(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn rx_trans_ovf(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn tx_trans_udf(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 27)
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DQS0_AFIFO_OVF` field.</div>"]
    #[inline(always)]
    pub fn dqs_afifo_ovf(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 28)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn bus_fifo1_udf(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn bus_fifo0_udf(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0xfc00_23f8;
}
