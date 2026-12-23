#[doc = "Register `PERI_CLK_CTRL119` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL119` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum I3C_MST_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: PLL_F160M_CLK."]
    PllF160m = 1,
    #[doc = "2: PLL_F120M_CLK."]
    PllF120m = 2,
}
impl From<I3C_MST_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: I3C_MST_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for I3C_MST_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for I3C_MST_CLK_SRC {}
impl crate::FieldReader<I3C_MST_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<I3C_MST_CLK_SRC> {
        match self.bits {
            0 => Some(I3C_MST_CLK_SRC::Xtal),
            1 => Some(I3C_MST_CLK_SRC::PllF160m),
            2 => Some(I3C_MST_CLK_SRC::PllF120m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == I3C_MST_CLK_SRC::Xtal
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == I3C_MST_CLK_SRC::PllF160m
    }
    #[doc = "PLL_F120M_CLK."]
    #[inline(always)]
    pub fn is_pll_f120m(&self) -> bool {
        *self == I3C_MST_CLK_SRC::PllF120m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, I3C_MST_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(I3C_MST_CLK_SRC::Xtal)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(I3C_MST_CLK_SRC::PllF160m)
    }
    #[doc = "PLL_F120M_CLK."]
    #[inline(always)]
    pub fn pll_f120m(self) -> &'a mut REG::W {
        self.variant(I3C_MST_CLK_SRC::PllF120m)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LCD_CAM_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: PLL_F160M_CLK."]
    PllF160m = 1,
    #[doc = "2: APLL_CLK."]
    Apll     = 2,
}
impl From<LCD_CAM_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: LCD_CAM_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LCD_CAM_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for LCD_CAM_CLK_SRC {}
impl crate::FieldReader<LCD_CAM_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LCD_CAM_CLK_SRC> {
        match self.bits {
            0 => Some(LCD_CAM_CLK_SRC::Xtal),
            1 => Some(LCD_CAM_CLK_SRC::PllF160m),
            2 => Some(LCD_CAM_CLK_SRC::Apll),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == LCD_CAM_CLK_SRC::Xtal
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == LCD_CAM_CLK_SRC::PllF160m
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == LCD_CAM_CLK_SRC::Apll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, LCD_CAM_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(LCD_CAM_CLK_SRC::Xtal)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(LCD_CAM_CLK_SRC::PllF160m)
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(LCD_CAM_CLK_SRC::Apll)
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
    pub fn parlio_tx_clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn parlio_tx_clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:17 - Reserved"]
    #[inline(always)]
    pub fn i3c_mst_clk_src_sel(&self) -> crate::FieldReader<I3C_MST_CLK_SRC> {
        <crate::FieldReader<I3C_MST_CLK_SRC>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn i3c_mst_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:26 - Reserved"]
    #[inline(always)]
    pub fn i3c_mst_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0xff) as u8)
    }
    #[doc = "Bits 27:28 - Reserved"]
    #[inline(always)]
    pub fn cam_clk_src_sel(&self) -> crate::FieldReader<LCD_CAM_CLK_SRC> {
        <crate::FieldReader<LCD_CAM_CLK_SRC>>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn cam_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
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
    pub fn parlio_tx_clk_div_numerator(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn parlio_tx_clk_div_denominator(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:17 - Reserved"]
    #[inline(always)]
    pub fn i3c_mst_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 2, I3C_MST_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 2, I3C_MST_CLK_SRC>>::new(self, 16)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn i3c_mst_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL119_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL119_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:26 - Reserved"]
    #[inline(always)]
    pub fn i3c_mst_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 8>>::new(self, 19)
    }
    #[doc = "Bits 27:28 - Reserved"]
    #[inline(always)]
    pub fn cam_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 2, LCD_CAM_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL119_SPEC, 2, LCD_CAM_CLK_SRC>>::new(self, 27)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn cam_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL119_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL119_SPEC>>::new(self, 29)
    }
}
#[doc = "`PERI_CLK_CTRL119` register"]
pub struct PERI_CLK_CTRL119_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL119_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
