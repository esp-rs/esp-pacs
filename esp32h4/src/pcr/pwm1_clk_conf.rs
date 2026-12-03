#[doc = "Register `PWM1_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PWM1_CLK_CONF` writer"]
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
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the pwm1 function clock."]
    #[inline(always)]
    pub fn pwm1_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 20:21 - Configures the clock source of MCPWM1.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F160M_CLK\\\\"]
    #[inline(always)]
    pub fn pwm1_clkm_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - set this field as 1 to activate pwm1 clkm."]
    #[inline(always)]
    pub fn pwm1_clkm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the pwm1 function clock."]
    #[inline(always)]
    pub fn pwm1_div_num(&mut self) -> crate::FieldWriter<'_, PWM1_CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, PWM1_CLK_CONF_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bits 20:21 - Configures the clock source of MCPWM1.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F160M_CLK\\\\"]
    #[inline(always)]
    pub fn pwm1_clkm_sel(&mut self) -> crate::FieldWriter<'_, PWM1_CLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, PWM1_CLK_CONF_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bit 22 - set this field as 1 to activate pwm1 clkm."]
    #[inline(always)]
    pub fn pwm1_clkm_en(&mut self) -> crate::BitWriter<'_, PWM1_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, PWM1_CLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`PWM1_CLK_CONF` register"]
pub struct PWM1_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for PWM1_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000;
}
