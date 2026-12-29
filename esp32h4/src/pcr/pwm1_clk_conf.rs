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
#[doc = "Configures the clock source of MCPWM1.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F160M_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLKM_SEL {
    #[doc = "0: XTAL_CLK (32 MHz)."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F96M_CLK (96 MHz)."]
    PllF96m = 2,
}
impl From<CLKM_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLKM_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLKM_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLKM_SEL {}
impl crate::FieldReader<CLKM_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CLKM_SEL> {
        match self.bits {
            0 => Some(CLKM_SEL::Xtal),
            1 => Some(CLKM_SEL::RcFast),
            2 => Some(CLKM_SEL::PllF96m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CLKM_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CLKM_SEL::RcFast
    }
    #[doc = "PLL_F96M_CLK (96 MHz)."]
    #[inline(always)]
    pub fn is_pll_f96m(&self) -> bool {
        *self == CLKM_SEL::PllF96m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLKM_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CLKM_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CLKM_SEL::RcFast)
    }
    #[doc = "PLL_F96M_CLK (96 MHz)."]
    #[inline(always)]
    pub fn pll_f96m(self) -> &'a mut REG::W {
        self.variant(CLKM_SEL::PllF96m)
    }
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
    pub fn pwm1_clkm_sel(&self) -> crate::FieldReader<CLKM_SEL> {
        <crate::FieldReader<CLKM_SEL>>::new(((self.bits >> 20) & 3) as u8)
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
    pub fn pwm1_clkm_sel(&mut self) -> crate::FieldWriter<'_, PWM1_CLK_CONF_SPEC, 2, CLKM_SEL> {
        <crate::FieldWriter<'_, PWM1_CLK_CONF_SPEC, 2, CLKM_SEL>>::new(self, 20)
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
