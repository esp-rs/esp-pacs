#[doc = "Register `PWM_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PWM_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "set this field to select clock-source. 0(default): do not select anyone clock, 1: 160MHz, 2: XTAL, 3: FOSC.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PWM_CLKM_SEL {
    #[doc = "0: No clock selected."]
    None     = 0,
    #[doc = "1: PLL_F160M_CLK."]
    PllF160m = 1,
    #[doc = "2: XTAL_CLK."]
    Xtal     = 2,
    #[doc = "3: RC_FAST_CLK."]
    RcFast   = 3,
}
impl From<PWM_CLKM_SEL> for u8 {
    #[inline(always)]
    fn from(variant: PWM_CLKM_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PWM_CLKM_SEL {
    type Ux = u8;
}
impl crate::IsEnum for PWM_CLKM_SEL {}
impl crate::FieldReader<PWM_CLKM_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PWM_CLKM_SEL {
        match self.bits {
            0 => PWM_CLKM_SEL::None,
            1 => PWM_CLKM_SEL::PllF160m,
            2 => PWM_CLKM_SEL::Xtal,
            3 => PWM_CLKM_SEL::RcFast,
            _ => unreachable!(),
        }
    }
    #[doc = "No clock selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == PWM_CLKM_SEL::None
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == PWM_CLKM_SEL::PllF160m
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == PWM_CLKM_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == PWM_CLKM_SEL::RcFast
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, PWM_CLKM_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No clock selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(PWM_CLKM_SEL::None)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(PWM_CLKM_SEL::PllF160m)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(PWM_CLKM_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(PWM_CLKM_SEL::RcFast)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the pwm function clock."]
    #[inline(always)]
    pub fn pwm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 20:21 - set this field to select clock-source. 0(default): do not select anyone clock, 1: 160MHz, 2: XTAL, 3: FOSC."]
    #[inline(always)]
    pub fn pwm_clkm_sel(&self) -> crate::FieldReader<PWM_CLKM_SEL> {
        <crate::FieldReader<PWM_CLKM_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - set this field as 1 to activate pwm clkm."]
    #[inline(always)]
    pub fn pwm_clkm_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the pwm function clock."]
    #[inline(always)]
    pub fn pwm_div_num(&mut self) -> crate::FieldWriter<'_, PWM_CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, PWM_CLK_CONF_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bits 20:21 - set this field to select clock-source. 0(default): do not select anyone clock, 1: 160MHz, 2: XTAL, 3: FOSC."]
    #[inline(always)]
    pub fn pwm_clkm_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PWM_CLK_CONF_SPEC, 2, PWM_CLKM_SEL, crate::Safe> {
        <crate::FieldWriter<'_, PWM_CLK_CONF_SPEC, 2, PWM_CLKM_SEL, crate::Safe>>::new(self, 20)
    }
    #[doc = "Bit 22 - set this field as 1 to activate pwm clkm."]
    #[inline(always)]
    pub fn pwm_clkm_en(&mut self) -> crate::BitWriter<'_, PWM_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, PWM_CLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`PWM_CLK_CONF` register"]
pub struct PWM_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for PWM_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_4000;
}
