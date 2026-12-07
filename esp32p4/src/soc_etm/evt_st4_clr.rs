#[doc = "Register `EVT_ST4_CLR` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to clear MCPWM1_evt_op0_tee2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm1_evt_op0_tee2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to clear MCPWM1_evt_op1_tee2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm1_evt_op1_tee2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to clear MCPWM1_evt_op2_tee2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm1_evt_op2_tee2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to clear ADC_evt_conv_cmplt0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_conv_cmplt0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to clear ADC_evt_eq_above_thresh0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_eq_above_thresh0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to clear ADC_evt_eq_above_thresh1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_eq_above_thresh1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to clear ADC_evt_eq_below_thresh0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_eq_below_thresh0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to clear ADC_evt_eq_below_thresh1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_eq_below_thresh1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to clear ADC_evt_result_done0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_result_done0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to clear ADC_evt_stopped0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_stopped0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to clear ADC_evt_started0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_started0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to clear REGDMA_evt_done0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn regdma_evt_done0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to clear REGDMA_evt_done1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn regdma_evt_done1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to clear REGDMA_evt_done2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn regdma_evt_done2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether or not to clear REGDMA_evt_done3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn regdma_evt_done3_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures whether or not to clear REGDMA_evt_err0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn regdma_evt_err0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Configures whether or not to clear REGDMA_evt_err1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn regdma_evt_err1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to clear REGDMA_evt_err2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn regdma_evt_err2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Configures whether or not to clear REGDMA_evt_err3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn regdma_evt_err3_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures whether or not to clear TMPSNSR_evt_over_limit trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn tmpsnsr_evt_over_limit_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether or not to clear I2S0_evt_rx_done trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s0_evt_rx_done_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether or not to clear I2S0_evt_tx_done trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s0_evt_tx_done_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures whether or not to clear I2S0_evt_x_words_received trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s0_evt_x_words_received_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Configures whether or not to clear I2S0_evt_x_words_sent trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s0_evt_x_words_sent_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Configures whether or not to clear I2S1_evt_rx_done trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s1_evt_rx_done_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Configures whether or not to clear I2S1_evt_tx_done trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s1_evt_tx_done_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Configures whether or not to clear I2S1_evt_x_words_received trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s1_evt_x_words_received_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configures whether or not to clear I2S1_evt_x_words_sent trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s1_evt_x_words_sent_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether or not to clear I2S2_evt_rx_done trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s2_evt_rx_done_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether or not to clear I2S2_evt_tx_done trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s2_evt_tx_done_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures whether or not to clear I2S2_evt_x_words_received trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s2_evt_x_words_received_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether or not to clear I2S2_evt_x_words_sent trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s2_evt_x_words_sent_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST4_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST4_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`EVT_ST4_CLR` register"]
pub struct EVT_ST4_CLR_SPEC;
unsafe impl crate::RegisterSpec for EVT_ST4_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
