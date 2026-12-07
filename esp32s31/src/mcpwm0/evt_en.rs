#[doc = "Register `EVT_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EVT_EN` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable timer0 stop event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_stop_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable timer1 stop event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_stop_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable timer2 stop event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_stop_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to enable timer0 equal zero event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_tez_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to enable timer1 equal zero event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_tez_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to enable timer2 equal zero event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_tez_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to enable timer0 equal period event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_tep_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to enable timer1 equal period event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_tep_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to enable timer2 equal period event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_tep_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether or not to enable PWM generator0 timer equal a event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op0_tea_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures whether or not to enable PWM generator1 timer equal a event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op1_tea_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures whether or not to enable PWM generator2 timer equal a event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op2_tea_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures whether or not to enable PWM generator0 timer equal b event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op0_teb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures whether or not to enable PWM generator1 timer equal b event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op1_teb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Configures whether or not to enable PWM generator2 timer equal b event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op2_teb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Configures whether or not to enable fault0 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Configures whether or not to enable fault1 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures whether or not to enable fault2 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Configures whether or not to enable fault0 clear event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f0_clr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Configures whether or not to enable fault1 clear event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f1_clr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Configures whether or not to enable fault2 clear event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f2_clr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Configures whether or not to enable cycle-by-cycle trip0 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz0_cbc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Configures whether or not to enable cycle-by-cycle trip1 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz1_cbc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Configures whether or not to enable cycle-by-cycle trip2 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz2_cbc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Configures whether or not to enable one-shot trip0 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz0_ost_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Configures whether or not to enable one-shot trip1 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz1_ost_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Configures whether or not to enable one-shot trip2 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz2_ost_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Configures whether or not to enable capture0 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_cap0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Configures whether or not to enable capture1 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_cap1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures whether or not to enable capture2 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_cap2_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures whether or not to enable timer0 stop event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_stop_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable timer1 stop event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_stop_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable timer2 stop event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_stop_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to enable timer0 equal zero event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_tez_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to enable timer1 equal zero event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_tez_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to enable timer2 equal zero event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_tez_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to enable timer0 equal period event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_tep_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to enable timer1 equal period event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_tep_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to enable timer2 equal period event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_tep_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to enable PWM generator0 timer equal a event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op0_tea_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to enable PWM generator1 timer equal a event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op1_tea_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to enable PWM generator2 timer equal a event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op2_tea_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to enable PWM generator0 timer equal b event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op0_teb_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to enable PWM generator1 timer equal b event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op1_teb_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether or not to enable PWM generator2 timer equal b event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op2_teb_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures whether or not to enable fault0 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f0_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Configures whether or not to enable fault1 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f1_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to enable fault2 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f2_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Configures whether or not to enable fault0 clear event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f0_clr_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures whether or not to enable fault1 clear event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f1_clr_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether or not to enable fault2 clear event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_f2_clr_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether or not to enable cycle-by-cycle trip0 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz0_cbc_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures whether or not to enable cycle-by-cycle trip1 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz1_cbc_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Configures whether or not to enable cycle-by-cycle trip2 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz2_cbc_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Configures whether or not to enable one-shot trip0 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz0_ost_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Configures whether or not to enable one-shot trip1 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz1_ost_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Configures whether or not to enable one-shot trip2 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_tz2_ost_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configures whether or not to enable capture0 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_cap0_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether or not to enable capture1 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_cap1_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether or not to enable capture2 event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_cap2_en(&mut self) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, 29)
    }
}
#[doc = "`EVT_EN` register"]
pub struct EVT_EN_SPEC;
unsafe impl crate::RegisterSpec for EVT_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
