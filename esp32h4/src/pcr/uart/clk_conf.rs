#[doc = "Register `CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the clock source of UART0.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SCLK_SEL {
    #[doc = "0: XTAL_CLK (32 MHz)."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F48M_CLK (48 MHz)."]
    PllF48m = 2,
}
impl From<SCLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SCLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SCLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SCLK_SEL {}
impl crate::FieldReader<SCLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SCLK_SEL> {
        match self.bits {
            0 => Some(SCLK_SEL::Xtal),
            1 => Some(SCLK_SEL::RcFast),
            2 => Some(SCLK_SEL::PllF48m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == SCLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == SCLK_SEL::RcFast
    }
    #[doc = "PLL_F48M_CLK (48 MHz)."]
    #[inline(always)]
    pub fn is_pll_f48m(&self) -> bool {
        *self == SCLK_SEL::PllF48m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SCLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(SCLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(SCLK_SEL::RcFast)
    }
    #[doc = "PLL_F48M_CLK (48 MHz)."]
    #[inline(always)]
    pub fn pll_f48m(self) -> &'a mut REG::W {
        self.variant(SCLK_SEL::PllF48m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - The denominator of the frequency divider factor of the uart0 function clock."]
    #[inline(always)]
    pub fn sclk_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - The numerator of the frequency divider factor of the uart0 function clock."]
    #[inline(always)]
    pub fn sclk_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the uart0 function clock."]
    #[inline(always)]
    pub fn sclk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 20:21 - Configures the clock source of UART0.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn sclk_sel(&self) -> crate::FieldReader<SCLK_SEL> {
        <crate::FieldReader<SCLK_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable uart0 function clock"]
    #[inline(always)]
    pub fn sclk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:5 - The denominator of the frequency divider factor of the uart0 function clock."]
    #[inline(always)]
    pub fn sclk_div_a(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11 - The numerator of the frequency divider factor of the uart0 function clock."]
    #[inline(always)]
    pub fn sclk_div_b(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the uart0 function clock."]
    #[inline(always)]
    pub fn sclk_div_num(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bits 20:21 - Configures the clock source of UART0.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn sclk_sel(&mut self) -> crate::FieldWriter<'_, CLK_CONF_SPEC, 2, SCLK_SEL> {
        <crate::FieldWriter<'_, CLK_CONF_SPEC, 2, SCLK_SEL>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable uart0 function clock"]
    #[inline(always)]
    pub fn sclk_en(&mut self) -> crate::BitWriter<'_, CLK_CONF_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`CLK_CONF` register"]
pub struct CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0000;
}
