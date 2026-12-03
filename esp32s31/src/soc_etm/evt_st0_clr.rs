#[doc = "Register `EVT_ST0_CLR` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to clear GPIO_evt_ch0_rise_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch0_rise_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to clear GPIO_evt_ch1_rise_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch1_rise_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to clear GPIO_evt_ch2_rise_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch2_rise_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to clear GPIO_evt_ch3_rise_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch3_rise_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to clear GPIO_evt_ch4_rise_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch4_rise_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to clear GPIO_evt_ch5_rise_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch5_rise_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to clear GPIO_evt_ch6_rise_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch6_rise_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to clear GPIO_evt_ch7_rise_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch7_rise_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to clear GPIO_evt_ch0_fall_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch0_fall_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to clear GPIO_evt_ch1_fall_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch1_fall_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to clear GPIO_evt_ch2_fall_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch2_fall_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to clear GPIO_evt_ch3_fall_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch3_fall_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to clear GPIO_evt_ch4_fall_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch4_fall_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to clear GPIO_evt_ch5_fall_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch5_fall_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether or not to clear GPIO_evt_ch6_fall_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch6_fall_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures whether or not to clear GPIO_evt_ch7_fall_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch7_fall_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Configures whether or not to clear GPIO_evt_ch0_any_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch0_any_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to clear GPIO_evt_ch1_any_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch1_any_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Configures whether or not to clear GPIO_evt_ch2_any_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch2_any_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures whether or not to clear GPIO_evt_ch3_any_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch3_any_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether or not to clear GPIO_evt_ch4_any_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch4_any_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether or not to clear GPIO_evt_ch5_any_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch5_any_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures whether or not to clear GPIO_evt_ch6_any_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch6_any_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Configures whether or not to clear GPIO_evt_ch7_any_edge trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gpio_evt_ch7_any_edge_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Configures whether or not to clear LEDC0_evt_duty_chng_end_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch0_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Configures whether or not to clear LEDC0_evt_duty_chng_end_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch1_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Configures whether or not to clear LEDC0_evt_duty_chng_end_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch2_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configures whether or not to clear LEDC0_evt_duty_chng_end_ch3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch3_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether or not to clear LEDC0_evt_duty_chng_end_ch4 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch4_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether or not to clear LEDC0_evt_duty_chng_end_ch5 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch5_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures whether or not to clear LEDC0_evt_duty_chng_end_ch6 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch6_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether or not to clear LEDC0_evt_duty_chng_end_ch7 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch7_st_clr(&mut self) -> crate::BitWriter<'_, EVT_ST0_CLR_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`EVT_ST0_CLR` register"]
pub struct EVT_ST0_CLR_SPEC;
unsafe impl crate::RegisterSpec for EVT_ST0_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
