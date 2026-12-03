#[doc = "Register `HP_CLK_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_CLK_CTRL` writer"]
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
    #[doc = "Bit 17 - XTALx2 80M Clock Enalbe."]
    #[inline(always)]
    pub fn hp_xtalx2_80m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - HP SoC Root Clock Enable."]
    #[inline(always)]
    pub fn hp_root_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - XTAL 32K Clock Enable."]
    #[inline(always)]
    pub fn hp_xtal_32k_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - RC 32K Clock Enable."]
    #[inline(always)]
    pub fn hp_rc_32k_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - SOSC 150K Clock Enable."]
    #[inline(always)]
    pub fn hp_sosc_150k_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - PLL 8M Clock Enable."]
    #[inline(always)]
    pub fn hp_pll_80m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - AUDIO PLL Clock Enable."]
    #[inline(always)]
    pub fn hp_audio_pll_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - reserved"]
    #[inline(always)]
    pub fn hp_sdio_pll2_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - reserved"]
    #[inline(always)]
    pub fn hp_sdio_pll1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - reserved"]
    #[inline(always)]
    pub fn hp_sdio_pll0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - FOSC 20M Clock Enable."]
    #[inline(always)]
    pub fn hp_fosc_20m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - XTAL 40M Clock Enalbe."]
    #[inline(always)]
    pub fn hp_xtal_40m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - CPLL 300M Clock Enable."]
    #[inline(always)]
    pub fn hp_cpll_300m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - SPLL 480M Clock Enable."]
    #[inline(always)]
    pub fn hp_spll_480m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - MPLL 500M Clock Enable."]
    #[inline(always)]
    pub fn hp_mpll_500m_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 17 - XTALx2 80M Clock Enalbe."]
    #[inline(always)]
    pub fn hp_xtalx2_80m_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - HP SoC Root Clock Enable."]
    #[inline(always)]
    pub fn hp_root_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - XTAL 32K Clock Enable."]
    #[inline(always)]
    pub fn hp_xtal_32k_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - RC 32K Clock Enable."]
    #[inline(always)]
    pub fn hp_rc_32k_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - SOSC 150K Clock Enable."]
    #[inline(always)]
    pub fn hp_sosc_150k_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - PLL 8M Clock Enable."]
    #[inline(always)]
    pub fn hp_pll_80m_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - AUDIO PLL Clock Enable."]
    #[inline(always)]
    pub fn hp_audio_pll_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - reserved"]
    #[inline(always)]
    pub fn hp_sdio_pll2_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - reserved"]
    #[inline(always)]
    pub fn hp_sdio_pll1_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - reserved"]
    #[inline(always)]
    pub fn hp_sdio_pll0_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - FOSC 20M Clock Enable."]
    #[inline(always)]
    pub fn hp_fosc_20m_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - XTAL 40M Clock Enalbe."]
    #[inline(always)]
    pub fn hp_xtal_40m_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - CPLL 300M Clock Enable."]
    #[inline(always)]
    pub fn hp_cpll_300m_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - SPLL 480M Clock Enable."]
    #[inline(always)]
    pub fn hp_spll_480m_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - MPLL 500M Clock Enable."]
    #[inline(always)]
    pub fn hp_mpll_500m_clk_en(&mut self) -> crate::BitWriter<'_, HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_CLK_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_CLK_CTRL` register"]
pub struct HP_CLK_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HP_CLK_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xfffe_0000;
}
