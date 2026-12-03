#[doc = "Register `TIMER%s_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER%s_CFG0` writer"]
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
    #[doc = "Bits 0:7 - Configures the prescaler value of timer%s, so that the period of PT0_clk = Period of PWM_clk * (PWM_TIMER%s_PRESCALE + 1)"]
    #[inline(always)]
    pub fn timer_prescale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:23 - Configures the period shadow of PWM timer%s"]
    #[inline(always)]
    pub fn timer_period(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0xffff) as u16)
    }
    #[doc = "Bits 24:25 - Configures the update method for active register of PWM timer%s period.\\\\0: Immediate\\\\1: TEZ\\\\2: Sync\\\\3: TEZ or sync\\\\TEZ here and below means timer equal zero event"]
    #[inline(always)]
    pub fn timer_period_upmethod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the prescaler value of timer%s, so that the period of PT0_clk = Period of PWM_clk * (PWM_TIMER%s_PRESCALE + 1)"]
    #[inline(always)]
    pub fn timer_prescale(&mut self) -> crate::FieldWriter<'_, TIMER_CFG0_SPEC, 8> {
        <crate::FieldWriter<'_, TIMER_CFG0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:23 - Configures the period shadow of PWM timer%s"]
    #[inline(always)]
    pub fn timer_period(&mut self) -> crate::FieldWriter<'_, TIMER_CFG0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TIMER_CFG0_SPEC, 16, u16>>::new(self, 8)
    }
    #[doc = "Bits 24:25 - Configures the update method for active register of PWM timer%s period.\\\\0: Immediate\\\\1: TEZ\\\\2: Sync\\\\3: TEZ or sync\\\\TEZ here and below means timer equal zero event"]
    #[inline(always)]
    pub fn timer_period_upmethod(&mut self) -> crate::FieldWriter<'_, TIMER_CFG0_SPEC, 2> {
        <crate::FieldWriter<'_, TIMER_CFG0_SPEC, 2>>::new(self, 24)
    }
}
#[doc = "`TIMER%s_CFG0` register"]
pub struct TIMER_CFG0_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff00;
}
