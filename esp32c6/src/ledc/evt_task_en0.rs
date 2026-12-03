#[doc = "Register `EVT_TASK_EN0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EVT_TASK_EN0` writer"]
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
    #[doc = "Bit 0 - Ledc ch0 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Ledc ch1 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Ledc ch2 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Ledc ch3 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Ledc ch4 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Ledc ch5 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8 - Ledc ch0 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Ledc ch1 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Ledc ch2 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Ledc ch3 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Ledc ch4 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Ledc ch5 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16 - Ledc timer0 overflow event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time_ovf_timer0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Ledc timer1 overflow event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time_ovf_timer1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Ledc timer2 overflow event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time_ovf_timer2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Ledc timer3 overflow event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time_ovf_timer3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Ledc timer0 compare event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time0_cmp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Ledc timer1 compare event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time1_cmp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Ledc timer2 compare event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time2_cmp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Ledc timer3 compare event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time3_cmp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Ledc ch0 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Ledc ch1 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Ledc ch2 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Ledc ch3 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Ledc ch4 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Ledc ch5 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Ledc ch0 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Ledc ch1 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Ledc ch2 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Ledc ch3 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Ledc ch4 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Ledc ch5 duty change end event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_duty_chng_end_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 8 - Ledc ch0 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Ledc ch1 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Ledc ch2 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Ledc ch3 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Ledc ch4 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Ledc ch5 overflow count pulse event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_ovf_cnt_pls_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 16 - Ledc timer0 overflow event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time_ovf_timer0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Ledc timer1 overflow event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time_ovf_timer1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Ledc timer2 overflow event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time_ovf_timer2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Ledc timer3 overflow event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time_ovf_timer3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Ledc timer0 compare event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time0_cmp_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Ledc timer1 compare event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time1_cmp_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Ledc timer2 compare event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time2_cmp_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Ledc timer3 compare event enable register, write 1 to enable this event."]
    #[inline(always)]
    pub fn evt_time3_cmp_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Ledc ch0 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Ledc ch1 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Ledc ch2 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Ledc ch3 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Ledc ch4 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Ledc ch5 duty scale update task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_duty_scale_update_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN0_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN0_SPEC>>::new(self, 29)
    }
}
#[doc = "`EVT_TASK_EN0` register"]
pub struct EVT_TASK_EN0_SPEC;
unsafe impl crate::RegisterSpec for EVT_TASK_EN0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
