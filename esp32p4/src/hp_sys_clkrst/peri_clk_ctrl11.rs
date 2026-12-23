#[doc = "Register `PERI_CLK_CTRL11` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL11` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum I2S_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: APLL_CLK."]
    Apll     = 1,
    #[doc = "2: External MCLK from PAD_I2S_MCLK."]
    External = 2,
    #[doc = "3: PLL_F160M_CLK (chip rev >= v3.0)."]
    PllF160m = 3,
}
impl From<I2S_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: I2S_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for I2S_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for I2S_CLK_SRC {}
impl crate::FieldReader<I2S_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> I2S_CLK_SRC {
        match self.bits {
            0 => I2S_CLK_SRC::Xtal,
            1 => I2S_CLK_SRC::Apll,
            2 => I2S_CLK_SRC::External,
            3 => I2S_CLK_SRC::PllF160m,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == I2S_CLK_SRC::Xtal
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == I2S_CLK_SRC::Apll
    }
    #[doc = "External MCLK from PAD_I2S_MCLK."]
    #[inline(always)]
    pub fn is_external(&self) -> bool {
        *self == I2S_CLK_SRC::External
    }
    #[doc = "PLL_F160M_CLK (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == I2S_CLK_SRC::PllF160m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, I2S_CLK_SRC, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(I2S_CLK_SRC::Xtal)
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(I2S_CLK_SRC::Apll)
    }
    #[doc = "External MCLK from PAD_I2S_MCLK."]
    #[inline(always)]
    pub fn external(self) -> &'a mut REG::W {
        self.variant(I2S_CLK_SRC::External)
    }
    #[doc = "PLL_F160M_CLK (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(I2S_CLK_SRC::PllF160m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_clk_src_sel(&self) -> crate::FieldReader<I2S_CLK_SRC> {
        <crate::FieldReader<I2S_CLK_SRC>>::new(((self.bits >> 25) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL11_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL11_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_div_numerator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL11_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL11_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_div_denominator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL11_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL11_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL11_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL11_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn i2s0_rx_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL11_SPEC, 2, I2S_CLK_SRC, crate::Safe> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL11_SPEC, 2, I2S_CLK_SRC, crate::Safe>>::new(self, 25)
    }
}
#[doc = "`PERI_CLK_CTRL11` register"]
pub struct PERI_CLK_CTRL11_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL11_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
