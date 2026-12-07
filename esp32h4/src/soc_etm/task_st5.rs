#[doc = "Register `TASK_ST5` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TASK_ST5` writer"]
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
    #[doc = "Bit 0 - Represents I2S0_task_sync_check trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn i2s0_task_sync_check_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents ULP_task_wakeup_cpu trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ulp_task_wakeup_cpu_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents ULP_task_int_cpu trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ulp_task_int_cpu_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents RTC_task_start trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn rtc_task_start_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents RTC_task_stop trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn rtc_task_stop_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents RTC_task_clr trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn rtc_task_clr_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents RTC_task_triggerflw trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn rtc_task_triggerflw_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents GDMA_task_in_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents GDMA_task_in_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents GDMA_task_in_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents GDMA_task_in_start_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents GDMA_task_in_start_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents GDMA_task_out_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents GDMA_task_out_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents GDMA_task_out_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents GDMA_task_out_start_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Represents GDMA_task_out_start_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents PMU_task_sleep_req trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pmu_task_sleep_req_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Represents MODEM_task_g0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Represents MODEM_task_g1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents MODEM_task_g2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Represents MODEM_task_g3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Represents ZERO_DET_task_start trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_task_start_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Represents I2S0_task_sync_check trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn i2s0_task_sync_check_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Represents ULP_task_wakeup_cpu trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ulp_task_wakeup_cpu_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Represents ULP_task_int_cpu trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ulp_task_int_cpu_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Represents RTC_task_start trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn rtc_task_start_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Represents RTC_task_stop trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn rtc_task_stop_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Represents RTC_task_clr trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn rtc_task_clr_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Represents RTC_task_triggerflw trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn rtc_task_triggerflw_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Represents GDMA_task_in_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Represents GDMA_task_in_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Represents GDMA_task_in_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Represents GDMA_task_in_start_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch3_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Represents GDMA_task_in_start_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_in_start_ch4_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Represents GDMA_task_out_start_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Represents GDMA_task_out_start_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Represents GDMA_task_out_start_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Represents GDMA_task_out_start_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch3_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Represents GDMA_task_out_start_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_task_out_start_ch4_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Represents PMU_task_sleep_req trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pmu_task_sleep_req_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Represents MODEM_task_g0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g0_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Represents MODEM_task_g1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g1_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Represents MODEM_task_g2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g2_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Represents MODEM_task_g3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g3_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Represents ZERO_DET_task_start trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_task_start_st(&mut self) -> crate::BitWriter<'_, TASK_ST5_SPEC> {
        <crate::BitWriter<'_, TASK_ST5_SPEC>>::new(self, 22)
    }
}
#[doc = "`TASK_ST5` register"]
pub struct TASK_ST5_SPEC;
unsafe impl crate::RegisterSpec for TASK_ST5_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
