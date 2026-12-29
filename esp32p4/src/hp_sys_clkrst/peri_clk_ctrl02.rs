#[doc = "Register `PERI_CLK_CTRL02` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL02` writer"]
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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 9:12 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_edge_l(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x0f) as u8)
    }
    #[doc = "Bits 13:16 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_edge_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x0f) as u8)
    }
    #[doc = "Bits 17:20 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_edge_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x0f) as u8)
    }
    #[doc = "Bits 21:22 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_slf_clk_edge_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_drv_clk_edge_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_sam_clk_edge_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_slf_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_drv_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_sam_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_clk_src_sel(&self) -> crate::FieldReader<MIPI_DPHY_CLK_SRC> {
        <crate::FieldReader<MIPI_DPHY_CLK_SRC>>::new(((self.bits >> 30) & 3) as u8)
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
    pub fn sdio_ls_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_edge_cfg_update(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL02_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL02_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:12 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_edge_l(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 4> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 4>>::new(self, 9)
    }
    #[doc = "Bits 13:16 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_edge_h(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 4> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 4>>::new(self, 13)
    }
    #[doc = "Bits 17:20 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_edge_n(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 4> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 4>>::new(self, 17)
    }
    #[doc = "Bits 21:22 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_slf_clk_edge_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 2>>::new(self, 21)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_drv_clk_edge_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 2>>::new(self, 23)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_sam_clk_edge_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 2>>::new(self, 25)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_slf_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL02_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL02_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_drv_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL02_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL02_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_sam_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL02_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL02_SPEC>>::new(self, 29)
    }
    #[doc = "Bits 30:31 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dphy_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 2, MIPI_DPHY_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL02_SPEC, 2, MIPI_DPHY_CLK_SRC>>::new(self, 30)
    }
}
#[doc = "`PERI_CLK_CTRL02` register"]
pub struct PERI_CLK_CTRL02_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL02_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
