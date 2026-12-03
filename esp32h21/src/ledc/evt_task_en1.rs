#[doc = "Register `EVT_TASK_EN1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EVT_TASK_EN1` writer"]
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
    #[doc = "Bit 0 - Ledc timer0 res update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer0_res_update_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Ledc timer1 res update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer1_res_update_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Ledc timer2 res update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer2_res_update_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Ledc timer3 res update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer3_res_update_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Ledc timer0 capture task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer0_cap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Ledc timer1 capture task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer1_cap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Ledc timer2 capture task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer2_cap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Ledc timer3 capture task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer3_cap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Ledc ch0 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Ledc ch1 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Ledc ch2 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Ledc ch3 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Ledc ch4 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Ledc ch5 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16 - Ledc ch0 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Ledc ch1 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Ledc ch2 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Ledc ch3 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Ledc ch4 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Ledc ch5 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 24 - Ledc timer0 reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer0_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Ledc timer1 reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer1_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Ledc timer2 reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer2_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Ledc timer3 reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer3_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Ledc timer0 pause resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer0_pause_resume_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Ledc timer1 pause resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer1_pause_resume_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Ledc timer2 pause resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer2_pause_resume_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Ledc timer3 pause resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer3_pause_resume_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Ledc timer0 res update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer0_res_update_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Ledc timer1 res update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer1_res_update_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Ledc timer2 res update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer2_res_update_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Ledc timer3 res update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer3_res_update_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Ledc timer0 capture task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer0_cap_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Ledc timer1 capture task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer1_cap_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Ledc timer2 capture task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer2_cap_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Ledc timer3 capture task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer3_cap_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Ledc ch0 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Ledc ch1 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Ledc ch2 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Ledc ch3 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Ledc ch4 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Ledc ch5 signal out disable task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_sig_out_dis_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 16 - Ledc ch0 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Ledc ch1 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Ledc ch2 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Ledc ch3 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Ledc ch4 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Ledc ch5 overflow count reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_ovf_cnt_rst_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 24 - Ledc timer0 reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer0_rst_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Ledc timer1 reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer1_rst_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Ledc timer2 reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer2_rst_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Ledc timer3 reset task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer3_rst_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Ledc timer0 pause resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer0_pause_resume_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Ledc timer1 pause resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer1_pause_resume_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Ledc timer2 pause resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer2_pause_resume_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Ledc timer3 pause resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_timer3_pause_resume_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN1_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN1_SPEC>>::new(self, 31)
    }
}
#[doc = "`EVT_TASK_EN1` register"]
pub struct EVT_TASK_EN1_SPEC;
unsafe impl crate::RegisterSpec for EVT_TASK_EN1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
