#[doc = "Register `PERI_CLK_CTRL00` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL00` writer"]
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
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn flash_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn flash_pll_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn flash_core_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:11 - Reserved"]
    #[inline(always)]
    pub fn flash_core_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0xff) as u8)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn psram_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn psram_pll_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn psram_core_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn psram_core_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn pad_emac_ref_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn emac_rmii_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn emac_rmii_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn emac_rx_clk_src_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn emac_rx_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn flash_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn flash_pll_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn flash_core_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:11 - Reserved"]
    #[inline(always)]
    pub fn flash_core_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 8>>::new(self, 4)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn psram_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn psram_pll_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn psram_core_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn psram_core_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn pad_emac_ref_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn emac_rmii_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2>>::new(self, 25)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn emac_rmii_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn emac_rx_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn emac_rx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 29)
    }
}
#[doc = "`PERI_CLK_CTRL00` register"]
pub struct PERI_CLK_CTRL00_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL00_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc03c;
}
