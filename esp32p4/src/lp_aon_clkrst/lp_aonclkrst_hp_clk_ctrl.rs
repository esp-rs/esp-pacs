#[doc = "Register `LP_AONCLKRST_HP_CLK_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_HP_CLK_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "HP SoC Root Clock Source Select. 2'd0: xtal_40m, 2'd1: cpll_400m, 2'd2: fosc_20m.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum HP_ROOT_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal   = 0,
    #[doc = "1: CPLL_CLK."]
    Cpll   = 1,
    #[doc = "2: RC_FAST_CLK."]
    RcFast = 2,
}
impl From<HP_ROOT_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: HP_ROOT_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for HP_ROOT_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for HP_ROOT_CLK_SRC {}
impl crate::FieldReader<HP_ROOT_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<HP_ROOT_CLK_SRC> {
        match self.bits {
            0 => Some(HP_ROOT_CLK_SRC::Xtal),
            1 => Some(HP_ROOT_CLK_SRC::Cpll),
            2 => Some(HP_ROOT_CLK_SRC::RcFast),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == HP_ROOT_CLK_SRC::Xtal
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn is_cpll(&self) -> bool {
        *self == HP_ROOT_CLK_SRC::Cpll
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == HP_ROOT_CLK_SRC::RcFast
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, HP_ROOT_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(HP_ROOT_CLK_SRC::Xtal)
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn cpll(self) -> &'a mut REG::W {
        self.variant(HP_ROOT_CLK_SRC::Cpll)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(HP_ROOT_CLK_SRC::RcFast)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - HP SoC Root Clock Source Select. 2'd0: xtal_40m, 2'd1: cpll_400m, 2'd2: fosc_20m."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_root_clk_src_sel(&self) -> crate::FieldReader<HP_ROOT_CLK_SRC> {
        <crate::FieldReader<HP_ROOT_CLK_SRC>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - HP SoC Root Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_root_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - PARLIO TX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_parlio_tx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - PARLIO RX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_parlio_rx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - UART4 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart4_slp_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - UART3 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart3_slp_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - UART2 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart2_slp_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - UART1 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart1_slp_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - UART0 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart0_slp_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - I2S2 MCLK Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_i2s2_mclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - I2S1 MCLK Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_i2s1_mclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - I2S0 MCLK Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_i2s0_mclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - EMAC RX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_emac_tx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - EMAC TX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_emac_rx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - EMAC TXRX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_emac_txrx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - XTAL 32K Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_xtal_32k_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - RC 32K Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_rc_32k_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - SOSC 150K Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_sosc_150k_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - PLL 8M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pll_8m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - AUDIO PLL Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_audio_pll_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - SDIO PLL2 Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_sdio_pll2_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - SDIO PLL1 Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_sdio_pll1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - SDIO PLL0 Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_sdio_pll0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - FOSC 20M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_fosc_20m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - XTAL 40M Clock Enalbe."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_xtal_40m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - CPLL 400M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_cpll_400m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - SPLL 480M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_spll_480m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - MPLL 500M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_mpll_500m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - HP SoC Root Clock Source Select. 2'd0: xtal_40m, 2'd1: cpll_400m, 2'd2: fosc_20m."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_root_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC, 2, HP_ROOT_CLK_SRC> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC, 2, HP_ROOT_CLK_SRC>>::new(self, 0)
    }
    #[doc = "Bit 2 - HP SoC Root Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_root_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - PARLIO TX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_parlio_tx_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - PARLIO RX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_parlio_rx_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - UART4 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart4_slp_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - UART3 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart3_slp_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - UART2 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart2_slp_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - UART1 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart1_slp_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - UART0 SLP Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_uart0_slp_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - I2S2 MCLK Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_i2s2_mclk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - I2S1 MCLK Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_i2s1_mclk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - I2S0 MCLK Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_i2s0_mclk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - EMAC RX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_emac_tx_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - EMAC TX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_emac_rx_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - EMAC TXRX Clock From Pad Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pad_emac_txrx_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - XTAL 32K Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_xtal_32k_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - RC 32K Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_rc_32k_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - SOSC 150K Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_sosc_150k_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - PLL 8M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_pll_8m_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - AUDIO PLL Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_audio_pll_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - SDIO PLL2 Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_sdio_pll2_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - SDIO PLL1 Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_sdio_pll1_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - SDIO PLL0 Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_sdio_pll0_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - FOSC 20M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_fosc_20m_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - XTAL 40M Clock Enalbe."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_xtal_40m_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - CPLL 400M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_cpll_400m_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - SPLL 480M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_spll_480m_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - MPLL 500M Clock Enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_hp_mpll_500m_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_CLK_CTRL_SPEC>>::new(self, 28)
    }
}
#[doc = "`LP_AONCLKRST_HP_CLK_CTRL` register"]
pub struct LP_AONCLKRST_HP_CLK_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_HP_CLK_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1fff_fffc;
}
