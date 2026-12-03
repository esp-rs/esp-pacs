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
    #[doc = "Bit 0 - Ledc ch0 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Ledc ch1 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Ledc ch2 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Ledc ch3 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Ledc ch4 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Ledc ch5 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8 - Ledc ch0 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Ledc ch1 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Ledc ch2 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Ledc ch3 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Ledc ch4 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Ledc ch5 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16 - Ledc ch0 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Ledc ch1 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Ledc ch2 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Ledc ch3 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Ledc ch4 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Ledc ch5 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch5_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Ledc ch0 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Ledc ch1 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Ledc ch2 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Ledc ch3 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Ledc ch4 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Ledc ch5 gamma restart task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_restart_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 8 - Ledc ch0 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Ledc ch1 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Ledc ch2 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Ledc ch3 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Ledc ch4 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Ledc ch5 gamma pause task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_pause_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 16 - Ledc ch0 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch0_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Ledc ch1 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch1_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Ledc ch2 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch2_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Ledc ch3 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch3_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Ledc ch4 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch4_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Ledc ch5 gamma resume task enable register, write 1 to enable this task."]
    #[inline(always)]
    pub fn task_gamma_resume_ch5_en(&mut self) -> crate::BitWriter<'_, EVT_TASK_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_TASK_EN2_SPEC>>::new(self, 21)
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
