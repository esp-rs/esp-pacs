#[doc = "Register `I2S_RX_CLKM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `I2S_RX_CLKM_CONF` writer"]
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
    #[doc = "Bits 12:19 - Integral I2S clock divider value"]
    #[inline(always)]
    pub fn i2s_rx_clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 20:21 - Configures the clock source of I2S RX.\\\\ 0 (default): XTAL_CLK\\\\ 1: PLL_F120M_CLK\\\\ 2: PLL_F160M_CLK\\\\ 3: I2S_MCLK_in\\\\"]
    #[inline(always)]
    pub fn i2s_rx_clkm_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable i2s_rx function clock"]
    #[inline(always)]
    pub fn i2s_rx_clkm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Configures to select master clock.\\\\ 0 (default): I2S_TX_CLK\\\\ 1: I2S_RX_CLK\\\\"]
    #[inline(always)]
    pub fn i2s_mclk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 12:19 - Integral I2S clock divider value"]
    #[inline(always)]
    pub fn i2s_rx_clkm_div_num(&mut self) -> crate::FieldWriter<'_, I2S_RX_CLKM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, I2S_RX_CLKM_CONF_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bits 20:21 - Configures the clock source of I2S RX.\\\\ 0 (default): XTAL_CLK\\\\ 1: PLL_F120M_CLK\\\\ 2: PLL_F160M_CLK\\\\ 3: I2S_MCLK_in\\\\"]
    #[inline(always)]
    pub fn i2s_rx_clkm_sel(&mut self) -> crate::FieldWriter<'_, I2S_RX_CLKM_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, I2S_RX_CLKM_CONF_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable i2s_rx function clock"]
    #[inline(always)]
    pub fn i2s_rx_clkm_en(&mut self) -> crate::BitWriter<'_, I2S_RX_CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, I2S_RX_CLKM_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Configures to select master clock.\\\\ 0 (default): I2S_TX_CLK\\\\ 1: I2S_RX_CLK\\\\"]
    #[inline(always)]
    pub fn i2s_mclk_sel(&mut self) -> crate::BitWriter<'_, I2S_RX_CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, I2S_RX_CLKM_CONF_SPEC>>::new(self, 23)
    }
}
#[doc = "`I2S_RX_CLKM_CONF` register"]
pub struct I2S_RX_CLKM_CONF_SPEC;
unsafe impl crate::RegisterSpec for I2S_RX_CLKM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_2000;
}
