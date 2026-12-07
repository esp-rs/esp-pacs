#[doc = "Register `TASK_ST5_CLR` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to clear I2S0_task_sync_check trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn i2s0_task_sync_check_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to clear ULP_task_wakeup_cpu trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ulp_task_wakeup_cpu_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to clear ULP_task_int_cpu trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn ulp_task_int_cpu_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to clear RTC_task_start trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn rtc_task_start_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to clear RTC_task_stop trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn rtc_task_stop_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to clear RTC_task_clr trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn rtc_task_clr_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to clear RTC_task_triggerflw trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn rtc_task_triggerflw_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to clear GDMA_task_in_start_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch0_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to clear GDMA_task_in_start_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch1_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to clear GDMA_task_in_start_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch2_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to clear GDMA_task_in_start_ch3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch3_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to clear GDMA_task_in_start_ch4 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch4_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to clear GDMA_task_out_start_ch0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch0_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to clear GDMA_task_out_start_ch1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch1_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether or not to clear GDMA_task_out_start_ch2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch2_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures whether or not to clear GDMA_task_out_start_ch3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch3_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Configures whether or not to clear GDMA_task_out_start_ch4 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch4_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to clear PMU_task_sleep_req trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn pmu_task_sleep_req_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Configures whether or not to clear MODEM_task_g0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn modem_task_g0_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures whether or not to clear MODEM_task_g1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn modem_task_g1_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether or not to clear MODEM_task_g2 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn modem_task_g2_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether or not to clear MODEM_task_g3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn modem_task_g3_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures whether or not to clear ZERO_DET_task_start trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn zero_det_task_start_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST5_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_CLR_SPEC>>::new(self, 22)
    }
}
#[doc = "`TASK_ST5_CLR` register"]
pub struct TASK_ST5_CLR_SPEC;
unsafe impl crate::RegisterSpec for TASK_ST5_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
