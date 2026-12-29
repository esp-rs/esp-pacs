#[doc = "Register `PERI_CLK_CTRL19` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL19` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2S_MST_CLK_SEL {
    #[doc = "0: Bind MCLK output to I2S RX clock."]
    RxClk = 0,
    #[doc = "1: Bind MCLK output to I2S TX clock."]
    TxClk = 1,
}
impl From<I2S_MST_CLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: I2S_MST_CLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<I2S_MST_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> I2S_MST_CLK_SEL {
        match self.bits {
            false => I2S_MST_CLK_SEL::RxClk,
            true => I2S_MST_CLK_SEL::TxClk,
        }
    }
    #[doc = "Bind MCLK output to I2S RX clock."]
    #[inline(always)]
    pub fn is_rx_clk(&self) -> bool {
        *self == I2S_MST_CLK_SEL::RxClk
    }
    #[doc = "Bind MCLK output to I2S TX clock."]
    #[inline(always)]
    pub fn is_tx_clk(&self) -> bool {
        *self == I2S_MST_CLK_SEL::TxClk
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, I2S_MST_CLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Bind MCLK output to I2S RX clock."]
    #[inline(always)]
    pub fn rx_clk(self) -> &'a mut REG::W {
        self.variant(I2S_MST_CLK_SEL::RxClk)
    }
    #[doc = "Bind MCLK output to I2S TX clock."]
    #[inline(always)]
    pub fn tx_clk(self) -> &'a mut REG::W {
        self.variant(I2S_MST_CLK_SEL::TxClk)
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
    #[doc = "Bits 0:8 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_x(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:17 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_y(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x01ff) as u16)
    }
    #[doc = "Bits 18:26 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_z(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x01ff) as u16)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_yn1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn i2s2_mst_clk_sel(&self) -> crate::BitReader<I2S_MST_CLK_SEL> {
        <crate::BitReader<I2S_MST_CLK_SEL>>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:30 - Reserved"]
    #[inline(always)]
    pub fn lcd_clk_src_sel(&self) -> crate::FieldReader<LCD_CAM_CLK_SRC> {
        <crate::FieldReader<LCD_CAM_CLK_SRC>>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn lcd_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_x(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:17 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_y(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16>>::new(self, 9)
    }
    #[doc = "Bits 18:26 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_z(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 9, u16>>::new(self, 18)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn i2s2_tx_div_yn1(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn i2s2_mst_clk_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC, I2S_MST_CLK_SEL> {
        <crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC, I2S_MST_CLK_SEL>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - Reserved"]
    #[inline(always)]
    pub fn lcd_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 2, LCD_CAM_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL19_SPEC, 2, LCD_CAM_CLK_SRC>>::new(self, 29)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn lcd_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL19_SPEC>>::new(self, 31)
    }
}
#[doc = "`PERI_CLK_CTRL19` register"]
pub struct PERI_CLK_CTRL19_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL19_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
