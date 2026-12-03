#[doc = "Register `EVT_ST2_CLR` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to clear MCPWM0_evt_op2_tea trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op2_tea_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to clear MCPWM0_evt_op0_teb trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op0_teb_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to clear MCPWM0_evt_op1_teb trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op1_teb_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to clear MCPWM0_evt_op2_teb trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op2_teb_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to clear MCPWM0_evt_f0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_f0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to clear MCPWM0_evt_f1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_f1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to clear MCPWM0_evt_f2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_f2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to clear MCPWM0_evt_f0_clr trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_f0_clr_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to clear MCPWM0_evt_f1_clr trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_f1_clr_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to clear MCPWM0_evt_f2_clr trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_f2_clr_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to clear MCPWM0_evt_tz0_cbc trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_tz0_cbc_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to clear MCPWM0_evt_tz1_cbc trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_tz1_cbc_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to clear MCPWM0_evt_tz2_cbc trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_tz2_cbc_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to clear MCPWM0_evt_tz0_ost trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_tz0_ost_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether or not to clear MCPWM0_evt_tz1_ost trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_tz1_ost_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures whether or not to clear MCPWM0_evt_tz2_ost trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_tz2_ost_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Configures whether or not to clear MCPWM0_evt_cap0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_cap0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to clear MCPWM0_evt_cap1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_cap1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Configures whether or not to clear MCPWM0_evt_cap2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_cap2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures whether or not to clear MCPWM0_evt_op0_tee1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op0_tee1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether or not to clear MCPWM0_evt_op1_tee1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op1_tee1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether or not to clear MCPWM0_evt_op2_tee1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op2_tee1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures whether or not to clear MCPWM0_evt_op0_tee2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op0_tee2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Configures whether or not to clear MCPWM0_evt_op1_tee2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op1_tee2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Configures whether or not to clear MCPWM0_evt_op2_tee2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn mcpwm0_evt_op2_tee2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Configures whether or not to clear ADC_evt_conv_cmplt0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_conv_cmplt0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Configures whether or not to clear ADC_evt_eq_above_thresh0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_eq_above_thresh0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configures whether or not to clear ADC_evt_eq_above_thresh1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_eq_above_thresh1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether or not to clear ADC_evt_eq_below_thresh0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_eq_below_thresh0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether or not to clear ADC_evt_eq_below_thresh1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_eq_below_thresh1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures whether or not to clear ADC_evt_result_done0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_result_done0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether or not to clear ADC_evt_stopped0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn adc_evt_stopped0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST2_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST2_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`EVT_ST2_CLR` register"]
pub struct EVT_ST2_CLR_SPEC;
unsafe impl crate::RegisterSpec for EVT_ST2_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
