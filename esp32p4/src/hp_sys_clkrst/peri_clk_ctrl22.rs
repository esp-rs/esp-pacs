#[doc = "Register `PERI_CLK_CTRL22` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL22` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LEDC_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F80M_CLK."]
    PllF80m = 2,
}
impl From<LEDC_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: LEDC_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LEDC_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for LEDC_CLK_SRC {}
impl crate::FieldReader<LEDC_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LEDC_CLK_SRC> {
        match self.bits {
            0 => Some(LEDC_CLK_SRC::Xtal),
            1 => Some(LEDC_CLK_SRC::RcFast),
            2 => Some(LEDC_CLK_SRC::PllF80m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == LEDC_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == LEDC_CLK_SRC::RcFast
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == LEDC_CLK_SRC::PllF80m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, LEDC_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(LEDC_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(LEDC_CLK_SRC::RcFast)
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(LEDC_CLK_SRC::PllF80m)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RMT_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F80M_CLK."]
    PllF80m = 2,
}
impl From<RMT_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: RMT_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RMT_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for RMT_CLK_SRC {}
impl crate::FieldReader<RMT_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RMT_CLK_SRC> {
        match self.bits {
            0 => Some(RMT_CLK_SRC::Xtal),
            1 => Some(RMT_CLK_SRC::RcFast),
            2 => Some(RMT_CLK_SRC::PllF80m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == RMT_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == RMT_CLK_SRC::RcFast
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == RMT_CLK_SRC::PllF80m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, RMT_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(RMT_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(RMT_CLK_SRC::RcFast)
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(RMT_CLK_SRC::PllF80m)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ADC_CLK_SRC_SEL {
    #[doc = "0: ADC_DIGI_CLK_SRC_XTAL"]
    Xtal    = 0,
    #[doc = "1: ADC_DIGI_CLK_SRC_RC_FAST"]
    RcFast  = 1,
    #[doc = "2: ADC_DIGI_CLK_SRC_PLL_F80M"]
    PllF80m = 2,
}
impl From<ADC_CLK_SRC_SEL> for u8 {
    #[inline(always)]
    fn from(variant: ADC_CLK_SRC_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ADC_CLK_SRC_SEL {
    type Ux = u8;
}
impl crate::IsEnum for ADC_CLK_SRC_SEL {}
impl crate::FieldReader<ADC_CLK_SRC_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<ADC_CLK_SRC_SEL> {
        match self.bits {
            0 => Some(ADC_CLK_SRC_SEL::Xtal),
            1 => Some(ADC_CLK_SRC_SEL::RcFast),
            2 => Some(ADC_CLK_SRC_SEL::PllF80m),
            _ => None,
        }
    }
    #[doc = "ADC_DIGI_CLK_SRC_XTAL"]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == ADC_CLK_SRC_SEL::Xtal
    }
    #[doc = "ADC_DIGI_CLK_SRC_RC_FAST"]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == ADC_CLK_SRC_SEL::RcFast
    }
    #[doc = "ADC_DIGI_CLK_SRC_PLL_F80M"]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == ADC_CLK_SRC_SEL::PllF80m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, ADC_CLK_SRC_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "ADC_DIGI_CLK_SRC_XTAL"]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(ADC_CLK_SRC_SEL::Xtal)
    }
    #[doc = "ADC_DIGI_CLK_SRC_RC_FAST"]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(ADC_CLK_SRC_SEL::RcFast)
    }
    #[doc = "ADC_DIGI_CLK_SRC_PLL_F80M"]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(ADC_CLK_SRC_SEL::PllF80m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn ledc_clk_src_sel(&self) -> crate::FieldReader<LEDC_CLK_SRC> {
        <crate::FieldReader<LEDC_CLK_SRC>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn ledc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_src_sel(&self) -> crate::FieldReader<RMT_CLK_SRC> {
        <crate::FieldReader<RMT_CLK_SRC>>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:13 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0xff) as u8)
    }
    #[doc = "Bits 14:21 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bits 22:29 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0xff) as u8)
    }
    #[doc = "Bits 30:31 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_src_sel(&self) -> crate::FieldReader<ADC_CLK_SRC_SEL> {
        <crate::FieldReader<ADC_CLK_SRC_SEL>>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn ledc_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 2, LEDC_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 2, LEDC_CLK_SRC>>::new(self, 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn ledc_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL22_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL22_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 2, RMT_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 2, RMT_CLK_SRC>>::new(self, 3)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL22_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL22_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:13 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 8>>::new(self, 6)
    }
    #[doc = "Bits 14:21 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_div_numerator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 8>>::new(self, 14)
    }
    #[doc = "Bits 22:29 - Reserved"]
    #[inline(always)]
    pub fn rmt_clk_div_denominator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 8>>::new(self, 22)
    }
    #[doc = "Bits 30:31 - Reserved"]
    #[inline(always)]
    pub fn adc_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 2, ADC_CLK_SRC_SEL> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL22_SPEC, 2, ADC_CLK_SRC_SEL>>::new(self, 30)
    }
}
#[doc = "`PERI_CLK_CTRL22` register"]
pub struct PERI_CLK_CTRL22_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL22_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
