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
#[doc = "Select I2S Rx module source clock. 0: no clock. 1: APLL. 2: CLK160. 3: I2S_MCLK_in.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum I2S_RX_CLKM_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: PLL_F96M_CLK."]
    PllF96m = 1,
    #[doc = "2: XTAL_X2_CLK (64 MHz; PLL_F64M_CLK in TRM)."]
    XtalX2  = 2,
    #[doc = "3: External I2S_MCLK_in."]
    MclkIn  = 3,
}
impl From<I2S_RX_CLKM_SEL> for u8 {
    #[inline(always)]
    fn from(variant: I2S_RX_CLKM_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for I2S_RX_CLKM_SEL {
    type Ux = u8;
}
impl crate::IsEnum for I2S_RX_CLKM_SEL {}
impl crate::FieldReader<I2S_RX_CLKM_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> I2S_RX_CLKM_SEL {
        match self.bits {
            0 => I2S_RX_CLKM_SEL::Xtal,
            1 => I2S_RX_CLKM_SEL::PllF96m,
            2 => I2S_RX_CLKM_SEL::XtalX2,
            3 => I2S_RX_CLKM_SEL::MclkIn,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == I2S_RX_CLKM_SEL::Xtal
    }
    #[doc = "PLL_F96M_CLK."]
    #[inline(always)]
    pub fn is_pll_f96m(&self) -> bool {
        *self == I2S_RX_CLKM_SEL::PllF96m
    }
    #[doc = "XTAL_X2_CLK (64 MHz; PLL_F64M_CLK in TRM)."]
    #[inline(always)]
    pub fn is_xtal_x2(&self) -> bool {
        *self == I2S_RX_CLKM_SEL::XtalX2
    }
    #[doc = "External I2S_MCLK_in."]
    #[inline(always)]
    pub fn is_mclk_in(&self) -> bool {
        *self == I2S_RX_CLKM_SEL::MclkIn
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, I2S_RX_CLKM_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(I2S_RX_CLKM_SEL::Xtal)
    }
    #[doc = "PLL_F96M_CLK."]
    #[inline(always)]
    pub fn pll_f96m(self) -> &'a mut REG::W {
        self.variant(I2S_RX_CLKM_SEL::PllF96m)
    }
    #[doc = "XTAL_X2_CLK (64 MHz; PLL_F64M_CLK in TRM)."]
    #[inline(always)]
    pub fn xtal_x2(self) -> &'a mut REG::W {
        self.variant(I2S_RX_CLKM_SEL::XtalX2)
    }
    #[doc = "External I2S_MCLK_in."]
    #[inline(always)]
    pub fn mclk_in(self) -> &'a mut REG::W {
        self.variant(I2S_RX_CLKM_SEL::MclkIn)
    }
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
    #[doc = "Bits 20:21 - Select I2S Rx module source clock. 0: no clock. 1: APLL. 2: CLK160. 3: I2S_MCLK_in."]
    #[inline(always)]
    pub fn i2s_rx_clkm_sel(&self) -> crate::FieldReader<I2S_RX_CLKM_SEL> {
        <crate::FieldReader<I2S_RX_CLKM_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable i2s_rx function clock"]
    #[inline(always)]
    pub fn i2s_rx_clkm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - This field is used to select master-clock. 0(default): clk_i2s_rx, 1: clk_i2s_tx"]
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
    #[doc = "Bits 20:21 - Select I2S Rx module source clock. 0: no clock. 1: APLL. 2: CLK160. 3: I2S_MCLK_in."]
    #[inline(always)]
    pub fn i2s_rx_clkm_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, I2S_RX_CLKM_CONF_SPEC, 2, I2S_RX_CLKM_SEL, crate::Safe> {
        <crate::FieldWriter<'_, I2S_RX_CLKM_CONF_SPEC, 2, I2S_RX_CLKM_SEL, crate::Safe>>::new(
            self, 20,
        )
    }
    #[doc = "Bit 22 - Set 1 to enable i2s_rx function clock"]
    #[inline(always)]
    pub fn i2s_rx_clkm_en(&mut self) -> crate::BitWriter<'_, I2S_RX_CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, I2S_RX_CLKM_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - This field is used to select master-clock. 0(default): clk_i2s_rx, 1: clk_i2s_tx"]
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
