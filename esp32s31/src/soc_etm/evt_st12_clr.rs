#[doc = "Register `EVT_ST12_CLR` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to clear DMA2D_evt_out_total_eof_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_evt_out_total_eof_ch1_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to clear DMA2D_evt_out_total_eof_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_evt_out_total_eof_ch2_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to clear DMA2D_evt_out_total_eof_ch3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn dma2d_evt_out_total_eof_ch3_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to clear MODEM_evt_g0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn modem_evt_g0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to clear MODEM_evt_g1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn modem_evt_g1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to clear MODEM_evt_g2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn modem_evt_g2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to clear MODEM_evt_g3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn modem_evt_g3_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to clear ZERO_DET_evt_delay_channel_1_pos trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn zero_det_evt_delay_channel_1_pos_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to clear ZERO_DET_evt_delay_channel_2_pos trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn zero_det_evt_delay_channel_2_pos_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to clear ZERO_DET_evt_delay_channel_3_pos trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn zero_det_evt_delay_channel_3_pos_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to clear ZERO_DET_evt_delay_channel_1_neg trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn zero_det_evt_delay_channel_1_neg_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to clear ZERO_DET_evt_delay_channel_2_neg trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn zero_det_evt_delay_channel_2_neg_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to clear ZERO_DET_evt_delay_channel_3_neg trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn zero_det_evt_delay_channel_3_neg_st_clr(
        &mut self,
    ) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to clear CORDIC_evt_res_rdy trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn cordic_evt_res_rdy_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST12_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST12_CLR_SPEC>>::new(self, 13)
    }
}
#[doc = "`EVT_ST12_CLR` register"]
pub struct EVT_ST12_CLR_SPEC;
unsafe impl crate::RegisterSpec for EVT_ST12_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
