#[doc = "Register `TASK_ST3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TASK_ST3` writer"]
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
    #[doc = "Bit 0 - Represents LEDC1_task_duty_scale_update_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents LEDC1_task_duty_scale_update_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents LEDC1_task_duty_scale_update_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents LEDC1_task_duty_scale_update_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents LEDC1_task_duty_scale_update_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents LEDC1_task_duty_scale_update_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch5_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents LEDC1_task_duty_scale_update_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch6_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents LEDC1_task_duty_scale_update_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch7_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents LEDC1_task_timer0_cap trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer0_cap_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents LEDC1_task_timer1_cap trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer1_cap_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents LEDC1_task_timer2_cap trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer2_cap_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents LEDC1_task_timer3_cap trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer3_cap_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents LEDC1_task_sig_out_dis_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents LEDC1_task_sig_out_dis_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents LEDC1_task_sig_out_dis_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents LEDC1_task_sig_out_dis_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Represents LEDC1_task_sig_out_dis_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents LEDC1_task_sig_out_dis_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch5_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Represents LEDC1_task_sig_out_dis_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch6_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Represents LEDC1_task_sig_out_dis_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch7_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents LEDC1_task_ovf_cnt_rst_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Represents LEDC1_task_ovf_cnt_rst_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Represents LEDC1_task_ovf_cnt_rst_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Represents LEDC1_task_ovf_cnt_rst_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Represents LEDC1_task_ovf_cnt_rst_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Represents LEDC1_task_ovf_cnt_rst_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch5_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Represents LEDC1_task_ovf_cnt_rst_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch6_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Represents LEDC1_task_ovf_cnt_rst_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch7_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Represents LEDC1_task_timer0_rst trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer0_rst_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Represents LEDC1_task_timer1_rst trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer1_rst_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Represents LEDC1_task_timer2_rst trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer2_rst_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Represents LEDC1_task_timer3_rst trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer3_rst_st(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Represents LEDC1_task_duty_scale_update_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Represents LEDC1_task_duty_scale_update_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Represents LEDC1_task_duty_scale_update_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Represents LEDC1_task_duty_scale_update_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch3_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Represents LEDC1_task_duty_scale_update_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch4_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Represents LEDC1_task_duty_scale_update_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch5_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Represents LEDC1_task_duty_scale_update_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch6_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Represents LEDC1_task_duty_scale_update_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_duty_scale_update_ch7_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Represents LEDC1_task_timer0_cap trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer0_cap_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Represents LEDC1_task_timer1_cap trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer1_cap_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Represents LEDC1_task_timer2_cap trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer2_cap_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Represents LEDC1_task_timer3_cap trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer3_cap_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Represents LEDC1_task_sig_out_dis_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Represents LEDC1_task_sig_out_dis_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Represents LEDC1_task_sig_out_dis_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Represents LEDC1_task_sig_out_dis_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch3_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Represents LEDC1_task_sig_out_dis_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch4_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Represents LEDC1_task_sig_out_dis_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch5_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Represents LEDC1_task_sig_out_dis_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch6_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Represents LEDC1_task_sig_out_dis_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_sig_out_dis_ch7_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Represents LEDC1_task_ovf_cnt_rst_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch0_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Represents LEDC1_task_ovf_cnt_rst_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch1_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Represents LEDC1_task_ovf_cnt_rst_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch2_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Represents LEDC1_task_ovf_cnt_rst_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch3_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Represents LEDC1_task_ovf_cnt_rst_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch4_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Represents LEDC1_task_ovf_cnt_rst_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch5_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Represents LEDC1_task_ovf_cnt_rst_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch6_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Represents LEDC1_task_ovf_cnt_rst_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_ovf_cnt_rst_ch7_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Represents LEDC1_task_timer0_rst trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer0_rst_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Represents LEDC1_task_timer1_rst trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer1_rst_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Represents LEDC1_task_timer2_rst trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer2_rst_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Represents LEDC1_task_timer3_rst trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc1_task_timer3_rst_st(&mut self) -> crate::BitWriter<'_, TASK_ST3_SPEC> {
        <crate::BitWriter<'_, TASK_ST3_SPEC>>::new(self, 31)
    }
}
#[doc = "`TASK_ST3` register"]
pub struct TASK_ST3_SPEC;
unsafe impl crate::RegisterSpec for TASK_ST3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
