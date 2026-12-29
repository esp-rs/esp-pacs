#[doc = "Register `PERI_CLK_CTRL03` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL03` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MIPI_DPHY_CLK_SRC {
    #[doc = "0: PLL_F20M_CLK."]
    PllF20m = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F25M_CLK."]
    PllF25m = 2,
}
impl From<MIPI_DPHY_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: MIPI_DPHY_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MIPI_DPHY_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for MIPI_DPHY_CLK_SRC {}
impl crate::FieldReader<MIPI_DPHY_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MIPI_DPHY_CLK_SRC> {
        match self.bits {
            0 => Some(MIPI_DPHY_CLK_SRC::PllF20m),
            1 => Some(MIPI_DPHY_CLK_SRC::RcFast),
            2 => Some(MIPI_DPHY_CLK_SRC::PllF25m),
            _ => None,
        }
    }
    #[doc = "PLL_F20M_CLK."]
    #[inline(always)]
    pub fn is_pll_f20m(&self) -> bool {
        *self == MIPI_DPHY_CLK_SRC::PllF20m
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == MIPI_DPHY_CLK_SRC::RcFast
    }
    #[doc = "PLL_F25M_CLK."]
    #[inline(always)]
    pub fn is_pll_f25m(&self) -> bool {
        *self == MIPI_DPHY_CLK_SRC::PllF25m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, MIPI_DPHY_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "PLL_F20M_CLK."]
    #[inline(always)]
    pub fn pll_f20m(self) -> &'a mut REG::W {
        self.variant(MIPI_DPHY_CLK_SRC::PllF20m)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(MIPI_DPHY_CLK_SRC::RcFast)
    }
    #[doc = "PLL_F25M_CLK."]
    #[inline(always)]
    pub fn pll_f25m(self) -> &'a mut REG::W {
        self.variant(MIPI_DPHY_CLK_SRC::PllF25m)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MIPI_DSI_DPI_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: PLL_F240M_CLK."]
    PllF240m = 1,
    #[doc = "2: PLL_F160M_CLK."]
    PllF160m = 2,
    #[doc = "3: APLL_CLK (chip rev >= v3.0)."]
    Apll     = 3,
}
impl From<MIPI_DSI_DPI_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: MIPI_DSI_DPI_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MIPI_DSI_DPI_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for MIPI_DSI_DPI_CLK_SRC {}
impl crate::FieldReader<MIPI_DSI_DPI_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MIPI_DSI_DPI_CLK_SRC {
        match self.bits {
            0 => MIPI_DSI_DPI_CLK_SRC::Xtal,
            1 => MIPI_DSI_DPI_CLK_SRC::PllF240m,
            2 => MIPI_DSI_DPI_CLK_SRC::PllF160m,
            3 => MIPI_DSI_DPI_CLK_SRC::Apll,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == MIPI_DSI_DPI_CLK_SRC::Xtal
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn is_pll_f240m(&self) -> bool {
        *self == MIPI_DSI_DPI_CLK_SRC::PllF240m
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == MIPI_DSI_DPI_CLK_SRC::PllF160m
    }
    #[doc = "APLL_CLK (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == MIPI_DSI_DPI_CLK_SRC::Apll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, MIPI_DSI_DPI_CLK_SRC, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(MIPI_DSI_DPI_CLK_SRC::Xtal)
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn pll_f240m(self) -> &'a mut REG::W {
        self.variant(MIPI_DSI_DPI_CLK_SRC::PllF240m)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(MIPI_DSI_DPI_CLK_SRC::PllF160m)
    }
    #[doc = "APLL_CLK (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(MIPI_DSI_DPI_CLK_SRC::Apll)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MIPI_DSI_PLL_REF_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal = 0,
    #[doc = "1: APLL_CLK."]
    Apll = 1,
    #[doc = "2: CPLL_CLK."]
    Cpll = 2,
    #[doc = "3: SPLL_CLK."]
    Spll = 3,
    #[doc = "4: MPLL_CLK."]
    Mpll = 4,
}
impl From<MIPI_DSI_PLL_REF_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: MIPI_DSI_PLL_REF_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MIPI_DSI_PLL_REF_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for MIPI_DSI_PLL_REF_CLK_SRC {}
impl crate::FieldReader<MIPI_DSI_PLL_REF_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MIPI_DSI_PLL_REF_CLK_SRC> {
        match self.bits {
            0 => Some(MIPI_DSI_PLL_REF_CLK_SRC::Xtal),
            1 => Some(MIPI_DSI_PLL_REF_CLK_SRC::Apll),
            2 => Some(MIPI_DSI_PLL_REF_CLK_SRC::Cpll),
            3 => Some(MIPI_DSI_PLL_REF_CLK_SRC::Spll),
            4 => Some(MIPI_DSI_PLL_REF_CLK_SRC::Mpll),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == MIPI_DSI_PLL_REF_CLK_SRC::Xtal
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == MIPI_DSI_PLL_REF_CLK_SRC::Apll
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn is_cpll(&self) -> bool {
        *self == MIPI_DSI_PLL_REF_CLK_SRC::Cpll
    }
    #[doc = "SPLL_CLK."]
    #[inline(always)]
    pub fn is_spll(&self) -> bool {
        *self == MIPI_DSI_PLL_REF_CLK_SRC::Spll
    }
    #[doc = "MPLL_CLK."]
    #[inline(always)]
    pub fn is_mpll(&self) -> bool {
        *self == MIPI_DSI_PLL_REF_CLK_SRC::Mpll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, MIPI_DSI_PLL_REF_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(MIPI_DSI_PLL_REF_CLK_SRC::Xtal)
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(MIPI_DSI_PLL_REF_CLK_SRC::Apll)
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn cpll(self) -> &'a mut REG::W {
        self.variant(MIPI_DSI_PLL_REF_CLK_SRC::Cpll)
    }
    #[doc = "SPLL_CLK."]
    #[inline(always)]
    pub fn spll(self) -> &'a mut REG::W {
        self.variant(MIPI_DSI_PLL_REF_CLK_SRC::Spll)
    }
    #[doc = "MPLL_CLK."]
    #[inline(always)]
    pub fn mpll(self) -> &'a mut REG::W {
        self.variant(MIPI_DSI_PLL_REF_CLK_SRC::Mpll)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_cfg_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_pll_refclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Reserved"]
    #[inline(always)]
    pub fn mipi_csi_dphy_clk_src_sel(&self) -> crate::FieldReader<MIPI_DPHY_CLK_SRC> {
        <crate::FieldReader<MIPI_DPHY_CLK_SRC>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn mipi_csi_dphy_cfg_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dpiclk_src_sel(&self) -> crate::FieldReader<MIPI_DSI_DPI_CLK_SRC> {
        <crate::FieldReader<MIPI_DSI_DPI_CLK_SRC>>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dpiclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dpiclk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:18 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_pll_refclk_src_sel(&self) -> crate::FieldReader<MIPI_DSI_PLL_REF_CLK_SRC> {
        <crate::FieldReader<MIPI_DSI_PLL_REF_CLK_SRC>>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:26 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_pll_refclk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_cfg_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_pll_refclk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - Reserved"]
    #[inline(always)]
    pub fn mipi_csi_dphy_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 2, MIPI_DPHY_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 2, MIPI_DPHY_CLK_SRC>>::new(self, 2)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn mipi_csi_dphy_cfg_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:6 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dpiclk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 2, MIPI_DSI_DPI_CLK_SRC, crate::Safe> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 2, MIPI_DSI_DPI_CLK_SRC, crate::Safe>>::new(
            self, 5,
        )
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dpiclk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dpiclk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:18 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_pll_refclk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 3, MIPI_DSI_PLL_REF_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 3, MIPI_DSI_PLL_REF_CLK_SRC>>::new(self, 16)
    }
    #[doc = "Bits 19:26 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_pll_refclk_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 8>>::new(self, 19)
    }
}
#[doc = "`PERI_CLK_CTRL03` register"]
pub struct PERI_CLK_CTRL03_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL03_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0008_0000;
}
