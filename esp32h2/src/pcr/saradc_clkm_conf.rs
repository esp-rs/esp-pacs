#[doc = "Register `SARADC_CLKM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SARADC_CLKM_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "set this field to select clock-source. 0(default): XTAL, 1: 240MHz, 2: FOSC, 3: reserved.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SARADC_CLKM_SEL {
    #[doc = "0: ADC_DIGI_CLK_SRC_XTAL"]
    Xtal    = 0,
    #[doc = "1: ADC_DIGI_CLK_SRC_PLL_F96M"]
    PllF96m = 1,
    #[doc = "2: ADC_DIGI_CLK_SRC_RC_FAST"]
    RcFast  = 2,
}
impl From<SARADC_CLKM_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SARADC_CLKM_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SARADC_CLKM_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SARADC_CLKM_SEL {}
impl crate::FieldReader<SARADC_CLKM_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SARADC_CLKM_SEL> {
        match self.bits {
            0 => Some(SARADC_CLKM_SEL::Xtal),
            1 => Some(SARADC_CLKM_SEL::PllF96m),
            2 => Some(SARADC_CLKM_SEL::RcFast),
            _ => None,
        }
    }
    #[doc = "ADC_DIGI_CLK_SRC_XTAL"]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == SARADC_CLKM_SEL::Xtal
    }
    #[doc = "ADC_DIGI_CLK_SRC_PLL_F96M"]
    #[inline(always)]
    pub fn is_pll_f96m(&self) -> bool {
        *self == SARADC_CLKM_SEL::PllF96m
    }
    #[doc = "ADC_DIGI_CLK_SRC_RC_FAST"]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == SARADC_CLKM_SEL::RcFast
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SARADC_CLKM_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "ADC_DIGI_CLK_SRC_XTAL"]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(SARADC_CLKM_SEL::Xtal)
    }
    #[doc = "ADC_DIGI_CLK_SRC_PLL_F96M"]
    #[inline(always)]
    pub fn pll_f96m(self) -> &'a mut REG::W {
        self.variant(SARADC_CLKM_SEL::PllF96m)
    }
    #[doc = "ADC_DIGI_CLK_SRC_RC_FAST"]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(SARADC_CLKM_SEL::RcFast)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - The denominator of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - The numerator of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 20:21 - set this field to select clock-source. 0(default): XTAL, 1: 240MHz, 2: FOSC, 3: reserved."]
    #[inline(always)]
    pub fn saradc_clkm_sel(&self) -> crate::FieldReader<SARADC_CLKM_SEL> {
        <crate::FieldReader<SARADC_CLKM_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable saradc function clock"]
    #[inline(always)]
    pub fn saradc_clkm_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:5 - The denominator of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_a(&mut self) -> crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11 - The numerator of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_b(&mut self) -> crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the saradc function clock."]
    #[inline(always)]
    pub fn saradc_clkm_div_num(&mut self) -> crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bits 20:21 - set this field to select clock-source. 0(default): XTAL, 1: 240MHz, 2: FOSC, 3: reserved."]
    #[inline(always)]
    pub fn saradc_clkm_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 2, SARADC_CLKM_SEL> {
        <crate::FieldWriter<'_, SARADC_CLKM_CONF_SPEC, 2, SARADC_CLKM_SEL>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable saradc function clock"]
    #[inline(always)]
    pub fn saradc_clkm_en(&mut self) -> crate::BitWriter<'_, SARADC_CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, SARADC_CLKM_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`SARADC_CLKM_CONF` register"]
pub struct SARADC_CLKM_CONF_SPEC;
unsafe impl crate::RegisterSpec for SARADC_CLKM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_4000;
}
