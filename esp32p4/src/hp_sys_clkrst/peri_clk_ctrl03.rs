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
    pub fn mipi_csi_dphy_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn mipi_csi_dphy_cfg_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dpiclk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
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
    pub fn mipi_dsi_dphy_pll_refclk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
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
    pub fn mipi_csi_dphy_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn mipi_csi_dphy_cfg_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL03_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:6 - Reserved"]
    #[inline(always)]
    pub fn mipi_dsi_dpiclk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 2>>::new(self, 5)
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
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 3> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL03_SPEC, 3>>::new(self, 16)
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
