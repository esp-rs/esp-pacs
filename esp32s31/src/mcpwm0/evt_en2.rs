#[doc = "Register `EVT_EN2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EVT_EN2` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable PWM generator0 timer equal OP0_TSTMP_E1_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op0_tee1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable PWM generator1 timer equal OP1_TSTMP_E1_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op1_tee1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable PWM generator2 timer equal OP2_TSTMP_E1_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op2_tee1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to enable PWM generator0 timer equal OP0_TSTMP_E2_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op0_tee2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to enable PWM generator1 timer equal OP1_TSTMP_E2_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op1_tee2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to enable PWM generator2 timer equal OP2_TSTMP_E2_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op2_tee2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to enable timer0 equal tea event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_tea_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to enable timer1 equal tea event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_tea_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to enable timer2 equal tea event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_tea_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether or not to enable timer0 equal teb event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_teb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures whether or not to enable timer1 equal teb event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_teb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures whether or not to enable timer2 equal teb event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_teb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable PWM generator0 timer equal OP0_TSTMP_E1_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op0_tee1_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable PWM generator1 timer equal OP1_TSTMP_E1_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op1_tee1_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable PWM generator2 timer equal OP2_TSTMP_E1_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op2_tee1_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to enable PWM generator0 timer equal OP0_TSTMP_E2_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op0_tee2_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to enable PWM generator1 timer equal OP1_TSTMP_E2_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op1_tee2_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to enable PWM generator2 timer equal OP2_TSTMP_E2_REG event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_op2_tee2_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to enable timer0 equal tea event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_tea_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to enable timer1 equal tea event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_tea_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to enable timer2 equal tea event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_tea_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to enable timer0 equal teb event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer0_teb_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to enable timer1 equal teb event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer1_teb_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to enable timer2 equal teb event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn evt_timer2_teb_en(&mut self) -> crate::BitWriter<'_, EVT_EN2_SPEC> {
        <crate::BitWriter<'_, EVT_EN2_SPEC>>::new(self, 11)
    }
}
#[doc = "`EVT_EN2` register"]
pub struct EVT_EN2_SPEC;
unsafe impl crate::RegisterSpec for EVT_EN2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
