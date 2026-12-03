#[doc = "Register `TASK_ST2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TASK_ST2` writer"]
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
    #[doc = "Bit 0 - Represents LEDC0_task_timer0_pause trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_timer0_pause_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents LEDC0_task_timer1_pause trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_timer1_pause_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents LEDC0_task_timer2_pause trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_timer2_pause_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents LEDC0_task_timer3_pause trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_timer3_pause_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents LEDC0_task_gamma_restart_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents LEDC0_task_gamma_restart_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents LEDC0_task_gamma_restart_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents LEDC0_task_gamma_restart_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents LEDC0_task_gamma_restart_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents LEDC0_task_gamma_restart_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch5_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents LEDC0_task_gamma_restart_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch6_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents LEDC0_task_gamma_restart_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch7_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents LEDC0_task_gamma_pause_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents LEDC0_task_gamma_pause_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents LEDC0_task_gamma_pause_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents LEDC0_task_gamma_pause_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Represents LEDC0_task_gamma_pause_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents LEDC0_task_gamma_pause_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch5_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Represents LEDC0_task_gamma_pause_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch6_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Represents LEDC0_task_gamma_pause_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch7_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents LEDC0_task_gamma_resume_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Represents LEDC0_task_gamma_resume_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Represents LEDC0_task_gamma_resume_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Represents LEDC0_task_gamma_resume_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Represents LEDC0_task_gamma_resume_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Represents LEDC0_task_gamma_resume_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch5_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Represents LEDC0_task_gamma_resume_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch6_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Represents LEDC0_task_gamma_resume_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch7_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Represents LEDC1_task_timer0_res_update trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer0_res_update_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Represents LEDC1_task_timer1_res_update trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer1_res_update_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Represents LEDC1_task_timer2_res_update trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer2_res_update_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Represents LEDC1_task_timer3_res_update trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer3_res_update_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Represents LEDC0_task_timer0_pause trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_timer0_pause_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Represents LEDC0_task_timer1_pause trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_timer1_pause_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Represents LEDC0_task_timer2_pause trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_timer2_pause_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Represents LEDC0_task_timer3_pause trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_timer3_pause_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Represents LEDC0_task_gamma_restart_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Represents LEDC0_task_gamma_restart_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Represents LEDC0_task_gamma_restart_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Represents LEDC0_task_gamma_restart_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch3_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Represents LEDC0_task_gamma_restart_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch4_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Represents LEDC0_task_gamma_restart_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch5_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Represents LEDC0_task_gamma_restart_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch6_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Represents LEDC0_task_gamma_restart_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_restart_ch7_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Represents LEDC0_task_gamma_pause_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Represents LEDC0_task_gamma_pause_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Represents LEDC0_task_gamma_pause_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Represents LEDC0_task_gamma_pause_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch3_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Represents LEDC0_task_gamma_pause_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch4_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Represents LEDC0_task_gamma_pause_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch5_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Represents LEDC0_task_gamma_pause_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch6_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Represents LEDC0_task_gamma_pause_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_pause_ch7_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Represents LEDC0_task_gamma_resume_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Represents LEDC0_task_gamma_resume_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Represents LEDC0_task_gamma_resume_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Represents LEDC0_task_gamma_resume_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch3_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Represents LEDC0_task_gamma_resume_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch4_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Represents LEDC0_task_gamma_resume_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch5_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Represents LEDC0_task_gamma_resume_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch6_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Represents LEDC0_task_gamma_resume_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_task_gamma_resume_ch7_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Represents LEDC1_task_timer0_res_update trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer0_res_update_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Represents LEDC1_task_timer1_res_update trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer1_res_update_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Represents LEDC1_task_timer2_res_update trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer2_res_update_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Represents LEDC1_task_timer3_res_update trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer3_res_update_st(&mut self) -> crate::BitWriter<'_, TASK_ST2_SPEC> {
        <crate::BitWriter<'_, TASK_ST2_SPEC>>::new(self, 31)
    }
}
#[doc = "`TASK_ST2` register"]
pub struct TASK_ST2_SPEC;
unsafe impl crate::RegisterSpec for TASK_ST2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
