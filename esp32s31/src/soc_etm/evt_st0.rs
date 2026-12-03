#[doc = "Register `EVT_ST0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EVT_ST0` writer"]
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
    #[doc = "Bit 0 - Represents GPIO_evt_ch0_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch0_rise_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents GPIO_evt_ch1_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch1_rise_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents GPIO_evt_ch2_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch2_rise_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents GPIO_evt_ch3_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch3_rise_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents GPIO_evt_ch4_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch4_rise_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents GPIO_evt_ch5_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch5_rise_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents GPIO_evt_ch6_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch6_rise_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents GPIO_evt_ch7_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch7_rise_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents GPIO_evt_ch0_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch0_fall_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents GPIO_evt_ch1_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch1_fall_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents GPIO_evt_ch2_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch2_fall_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents GPIO_evt_ch3_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch3_fall_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents GPIO_evt_ch4_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch4_fall_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents GPIO_evt_ch5_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch5_fall_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents GPIO_evt_ch6_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch6_fall_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents GPIO_evt_ch7_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch7_fall_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Represents GPIO_evt_ch0_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch0_any_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents GPIO_evt_ch1_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch1_any_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Represents GPIO_evt_ch2_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch2_any_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Represents GPIO_evt_ch3_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch3_any_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents GPIO_evt_ch4_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch4_any_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Represents GPIO_evt_ch5_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch5_any_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Represents GPIO_evt_ch6_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch6_any_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Represents GPIO_evt_ch7_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch7_any_edge_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Represents LEDC0_evt_duty_chng_end_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Represents LEDC0_evt_duty_chng_end_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Represents LEDC0_evt_duty_chng_end_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Represents LEDC0_evt_duty_chng_end_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Represents LEDC0_evt_duty_chng_end_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Represents LEDC0_evt_duty_chng_end_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch5_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Represents LEDC0_evt_duty_chng_end_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch6_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Represents LEDC0_evt_duty_chng_end_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch7_st(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Represents GPIO_evt_ch0_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch0_rise_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Represents GPIO_evt_ch1_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch1_rise_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Represents GPIO_evt_ch2_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch2_rise_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Represents GPIO_evt_ch3_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch3_rise_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Represents GPIO_evt_ch4_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch4_rise_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Represents GPIO_evt_ch5_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch5_rise_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Represents GPIO_evt_ch6_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch6_rise_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Represents GPIO_evt_ch7_rise_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch7_rise_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Represents GPIO_evt_ch0_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch0_fall_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Represents GPIO_evt_ch1_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch1_fall_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Represents GPIO_evt_ch2_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch2_fall_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Represents GPIO_evt_ch3_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch3_fall_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Represents GPIO_evt_ch4_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch4_fall_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Represents GPIO_evt_ch5_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch5_fall_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Represents GPIO_evt_ch6_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch6_fall_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Represents GPIO_evt_ch7_fall_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch7_fall_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Represents GPIO_evt_ch0_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch0_any_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Represents GPIO_evt_ch1_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch1_any_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Represents GPIO_evt_ch2_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch2_any_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Represents GPIO_evt_ch3_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch3_any_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Represents GPIO_evt_ch4_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch4_any_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Represents GPIO_evt_ch5_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch5_any_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Represents GPIO_evt_ch6_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch6_any_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Represents GPIO_evt_ch7_any_edge trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gpio_evt_ch7_any_edge_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Represents LEDC0_evt_duty_chng_end_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Represents LEDC0_evt_duty_chng_end_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Represents LEDC0_evt_duty_chng_end_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch2_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Represents LEDC0_evt_duty_chng_end_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch3_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Represents LEDC0_evt_duty_chng_end_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch4_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Represents LEDC0_evt_duty_chng_end_ch5 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch5_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Represents LEDC0_evt_duty_chng_end_ch6 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch6_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Represents LEDC0_evt_duty_chng_end_ch7 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn ledc0_evt_duty_chng_end_ch7_st(&mut self) -> crate::BitWriter<'_, EVT_ST0_SPEC> {
        <crate::BitWriter<'_, EVT_ST0_SPEC>>::new(self, 31)
    }
}
#[doc = "`EVT_ST0` register"]
pub struct EVT_ST0_SPEC;
unsafe impl crate::RegisterSpec for EVT_ST0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
