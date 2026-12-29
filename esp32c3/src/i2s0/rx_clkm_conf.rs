#[doc = "Register `RX_CLKM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_CLKM_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Select I2S Rx module source clock. 0: no clock. 1: APLL. 2: CLK160. 3: I2S_MCLK_in.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_CLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: PLL_D2_CLK (240 MHz when BBPLL is 480 MHz)."]
    PllD2    = 1,
    #[doc = "2: PLL_F160M_CLK."]
    PllF160m = 2,
    #[doc = "3: External I2S_MCLK_in."]
    MclkIn   = 3,
}
impl From<RX_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: RX_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RX_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for RX_CLK_SEL {}
impl crate::FieldReader<RX_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_CLK_SEL {
        match self.bits {
            0 => RX_CLK_SEL::Xtal,
            1 => RX_CLK_SEL::PllD2,
            2 => RX_CLK_SEL::PllF160m,
            3 => RX_CLK_SEL::MclkIn,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == RX_CLK_SEL::Xtal
    }
    #[doc = "PLL_D2_CLK (240 MHz when BBPLL is 480 MHz)."]
    #[inline(always)]
    pub fn is_pll_d2(&self) -> bool {
        *self == RX_CLK_SEL::PllD2
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == RX_CLK_SEL::PllF160m
    }
    #[doc = "External I2S_MCLK_in."]
    #[inline(always)]
    pub fn is_mclk_in(&self) -> bool {
        *self == RX_CLK_SEL::MclkIn
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, RX_CLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(RX_CLK_SEL::Xtal)
    }
    #[doc = "PLL_D2_CLK (240 MHz when BBPLL is 480 MHz)."]
    #[inline(always)]
    pub fn pll_d2(self) -> &'a mut REG::W {
        self.variant(RX_CLK_SEL::PllD2)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(RX_CLK_SEL::PllF160m)
    }
    #[doc = "External I2S_MCLK_in."]
    #[inline(always)]
    pub fn mclk_in(self) -> &'a mut REG::W {
        self.variant(RX_CLK_SEL::MclkIn)
    }
}
#[doc = "0: UseI2S Tx module clock as I2S_MCLK_OUT. 1: UseI2S Rx module clock as I2S_MCLK_OUT.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MCLK_SEL {
    #[doc = "0: Use I2S TX unit clock as I2S_MCLK_OUT."]
    Tx = 0,
    #[doc = "1: Use I2S RX unit clock as I2S_MCLK_OUT."]
    Rx = 1,
}
impl From<MCLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: MCLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MCLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MCLK_SEL {
        match self.bits {
            false => MCLK_SEL::Tx,
            true => MCLK_SEL::Rx,
        }
    }
    #[doc = "Use I2S TX unit clock as I2S_MCLK_OUT."]
    #[inline(always)]
    pub fn is_tx(&self) -> bool {
        *self == MCLK_SEL::Tx
    }
    #[doc = "Use I2S RX unit clock as I2S_MCLK_OUT."]
    #[inline(always)]
    pub fn is_rx(&self) -> bool {
        *self == MCLK_SEL::Rx
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MCLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Use I2S TX unit clock as I2S_MCLK_OUT."]
    #[inline(always)]
    pub fn tx(self) -> &'a mut REG::W {
        self.variant(MCLK_SEL::Tx)
    }
    #[doc = "Use I2S RX unit clock as I2S_MCLK_OUT."]
    #[inline(always)]
    pub fn rx(self) -> &'a mut REG::W {
        self.variant(MCLK_SEL::Rx)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Integral I2S clock divider value"]
    #[inline(always)]
    pub fn rx_clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 26 - I2S Rx module clock enable signal."]
    #[inline(always)]
    pub fn rx_clk_active(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:28 - Select I2S Rx module source clock. 0: no clock. 1: APLL. 2: CLK160. 3: I2S_MCLK_in."]
    #[inline(always)]
    pub fn rx_clk_sel(&self) -> crate::FieldReader<RX_CLK_SEL> {
        <crate::FieldReader<RX_CLK_SEL>>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 29 - 0: UseI2S Tx module clock as I2S_MCLK_OUT. 1: UseI2S Rx module clock as I2S_MCLK_OUT."]
    #[inline(always)]
    pub fn mclk_sel(&self) -> crate::BitReader<MCLK_SEL> {
        <crate::BitReader<MCLK_SEL>>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Integral I2S clock divider value"]
    #[inline(always)]
    pub fn rx_clkm_div_num(&mut self) -> crate::FieldWriter<'_, RX_CLKM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, RX_CLKM_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 26 - I2S Rx module clock enable signal."]
    #[inline(always)]
    pub fn rx_clk_active(&mut self) -> crate::BitWriter<'_, RX_CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CLKM_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 27:28 - Select I2S Rx module source clock. 0: no clock. 1: APLL. 2: CLK160. 3: I2S_MCLK_in."]
    #[inline(always)]
    pub fn rx_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, RX_CLKM_CONF_SPEC, 2, RX_CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, RX_CLKM_CONF_SPEC, 2, RX_CLK_SEL, crate::Safe>>::new(self, 27)
    }
    #[doc = "Bit 29 - 0: UseI2S Tx module clock as I2S_MCLK_OUT. 1: UseI2S Rx module clock as I2S_MCLK_OUT."]
    #[inline(always)]
    pub fn mclk_sel(&mut self) -> crate::BitWriter<'_, RX_CLKM_CONF_SPEC, MCLK_SEL> {
        <crate::BitWriter<'_, RX_CLKM_CONF_SPEC, MCLK_SEL>>::new(self, 29)
    }
}
#[doc = "`RX_CLKM_CONF` register"]
pub struct RX_CLKM_CONF_SPEC;
unsafe impl crate::RegisterSpec for RX_CLKM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
