#[doc = "Register `CLKM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLKM_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set this bit to select I2S module clock source. 0: No clock. 1: APLL_CLK. 2: PLL_160M_CLK. 3: No clock.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_SEL {
    #[doc = "0: No clock selected."]
    None     = 0,
    #[doc = "1: APLL_CLK."]
    Apll     = 1,
    #[doc = "2: PLL_160M_CLK."]
    PllF160m = 2,
}
impl From<CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLK_SEL {}
impl crate::FieldReader<CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CLK_SEL> {
        match self.bits {
            0 => Some(CLK_SEL::None),
            1 => Some(CLK_SEL::Apll),
            2 => Some(CLK_SEL::PllF160m),
            _ => None,
        }
    }
    #[doc = "No clock selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == CLK_SEL::None
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == CLK_SEL::Apll
    }
    #[doc = "PLL_160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == CLK_SEL::PllF160m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No clock selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::None)
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::Apll)
    }
    #[doc = "PLL_160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::PllF160m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Integral I2S clock divider value."]
    #[inline(always)]
    pub fn clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:13 - Fractional clock divider numerator value."]
    #[inline(always)]
    pub fn clkm_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:19 - Fractional clock divider denominator value."]
    #[inline(always)]
    pub fn clkm_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x3f) as u8)
    }
    #[doc = "Bit 20 - Set this bit to enable clock gate."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:22 - Set this bit to select I2S module clock source. 0: No clock. 1: APLL_CLK. 2: PLL_160M_CLK. 3: No clock."]
    #[inline(always)]
    pub fn clk_sel(&self) -> crate::FieldReader<CLK_SEL> {
        <crate::FieldReader<CLK_SEL>>::new(((self.bits >> 21) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Integral I2S clock divider value."]
    #[inline(always)]
    pub fn clkm_div_num(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:13 - Fractional clock divider numerator value."]
    #[inline(always)]
    pub fn clkm_div_b(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 6>>::new(self, 8)
    }
    #[doc = "Bits 14:19 - Fractional clock divider denominator value."]
    #[inline(always)]
    pub fn clkm_div_a(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 6>>::new(self, 14)
    }
    #[doc = "Bit 20 - Set this bit to enable clock gate."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, CLKM_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bits 21:22 - Set this bit to select I2S module clock source. 0: No clock. 1: APLL_CLK. 2: PLL_160M_CLK. 3: No clock."]
    #[inline(always)]
    pub fn clk_sel(&mut self) -> crate::FieldWriter<'_, CLKM_CONF_SPEC, 2, CLK_SEL> {
        <crate::FieldWriter<'_, CLKM_CONF_SPEC, 2, CLK_SEL>>::new(self, 21)
    }
}
#[doc = "`CLKM_CONF` register"]
pub struct CLKM_CONF_SPEC;
unsafe impl crate::RegisterSpec for CLKM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
