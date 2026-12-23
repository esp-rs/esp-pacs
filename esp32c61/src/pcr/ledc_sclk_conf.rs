#[doc = "Register `LEDC_SCLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LEDC_SCLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the clock source of LEDC.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LEDC_SCLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F80M_CLK."]
    PllF80m = 2,
}
impl From<LEDC_SCLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: LEDC_SCLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LEDC_SCLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for LEDC_SCLK_SEL {}
impl crate::FieldReader<LEDC_SCLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LEDC_SCLK_SEL> {
        match self.bits {
            0 => Some(LEDC_SCLK_SEL::Xtal),
            1 => Some(LEDC_SCLK_SEL::RcFast),
            2 => Some(LEDC_SCLK_SEL::PllF80m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == LEDC_SCLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == LEDC_SCLK_SEL::RcFast
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == LEDC_SCLK_SEL::PllF80m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, LEDC_SCLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(LEDC_SCLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(LEDC_SCLK_SEL::RcFast)
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(LEDC_SCLK_SEL::PllF80m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 20:21 - Configures the clock source of LEDC.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn ledc_sclk_sel(&self) -> crate::FieldReader<LEDC_SCLK_SEL> {
        <crate::FieldReader<LEDC_SCLK_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable ledc function clock"]
    #[inline(always)]
    pub fn ledc_sclk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 20:21 - Configures the clock source of LEDC.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn ledc_sclk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, LEDC_SCLK_CONF_SPEC, 2, LEDC_SCLK_SEL> {
        <crate::FieldWriter<'_, LEDC_SCLK_CONF_SPEC, 2, LEDC_SCLK_SEL>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable ledc function clock"]
    #[inline(always)]
    pub fn ledc_sclk_en(&mut self) -> crate::BitWriter<'_, LEDC_SCLK_CONF_SPEC> {
        <crate::BitWriter<'_, LEDC_SCLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`LEDC_SCLK_CONF` register"]
pub struct LEDC_SCLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for LEDC_SCLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0000;
}
