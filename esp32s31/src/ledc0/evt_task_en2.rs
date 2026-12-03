#[doc = "Register `EVT_TASK_EN2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EVT_TASK_EN2` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH0 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH1 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH2 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH3 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH4 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH5 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH6 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch6_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH7 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch7_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH0 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH1 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH2 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH3 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH4 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH5 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH6 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch6_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH7 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch7_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH0 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH1 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH2 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH3 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH4 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH5 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH6 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch6_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH7 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch7_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH0 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH1 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH2 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH3 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH4 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH5 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH6 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch6_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to enable LEDC_TASK_GAMMA_RESTART_CH7 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_restart_ch7_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH0 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH1 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH2 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH3 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH4 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH5 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH6 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch6_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures whether or not to enable LEDC_TASK_GAMMA_PAUSE_CH7 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_pause_ch7_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH0 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH1 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH2 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH3 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH4 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH5 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH6 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch6_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Configures whether or not to enable LEDC_TASK_GAMMA_RESUME_CH7 task.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn task_gamma_resume_ch7_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 23)
    }
}
#[doc = "`EVT_TASK_EN2` register"]
pub struct EVT_TASK_EN2_SPEC;
unsafe impl crate::RegisterSpec for EVT_TASK_EN2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
