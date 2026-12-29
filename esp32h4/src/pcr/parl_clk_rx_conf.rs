#[doc = "Register `PARL_CLK_RX_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PARL_CLK_RX_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the clock source of Paraller IO RX\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F240M_CLK\\\\ 3: Use the clock from chip pin\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_SEL {
    #[doc = "0: XTAL_CLK (32 MHz)."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F96M_CLK (96 MHz)."]
    PllF96m = 2,
    #[doc = "3: External clock from GPIO pad."]
    Pad     = 3,
}
impl From<CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLK_SEL {}
impl crate::FieldReader<CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_SEL {
        match self.bits {
            0 => CLK_SEL::Xtal,
            1 => CLK_SEL::RcFast,
            2 => CLK_SEL::PllF96m,
            3 => CLK_SEL::Pad,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CLK_SEL::RcFast
    }
    #[doc = "PLL_F96M_CLK (96 MHz)."]
    #[inline(always)]
    pub fn is_pll_f96m(&self) -> bool {
        *self == CLK_SEL::PllF96m
    }
    #[doc = "External clock from GPIO pad."]
    #[inline(always)]
    pub fn is_pad(&self) -> bool {
        *self == CLK_SEL::Pad
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::RcFast)
    }
    #[doc = "PLL_F96M_CLK (96 MHz)."]
    #[inline(always)]
    pub fn pll_f96m(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::PllF96m)
    }
    #[doc = "External clock from GPIO pad."]
    #[inline(always)]
    pub fn pad(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::Pad)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:15 - The integral part of the frequency divider factor of the parl rx clock."]
    #[inline(always)]
    pub fn parl_clk_rx_div_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:17 - Configures the clock source of Paraller IO RX\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F240M_CLK\\\\ 3: Use the clock from chip pin\\\\"]
    #[inline(always)]
    pub fn parl_clk_rx_sel(&self) -> crate::FieldReader<CLK_SEL> {
        <crate::FieldReader<CLK_SEL>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18 - Set 1 to enable parl rx clock"]
    #[inline(always)]
    pub fn parl_clk_rx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Set 1 to reset parl rx module"]
    #[inline(always)]
    pub fn parl_rx_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - The integral part of the frequency divider factor of the parl rx clock."]
    #[inline(always)]
    pub fn parl_clk_rx_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, PARL_CLK_RX_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, PARL_CLK_RX_CONF_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:17 - Configures the clock source of Paraller IO RX\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F240M_CLK\\\\ 3: Use the clock from chip pin\\\\"]
    #[inline(always)]
    pub fn parl_clk_rx_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PARL_CLK_RX_CONF_SPEC, 2, CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, PARL_CLK_RX_CONF_SPEC, 2, CLK_SEL, crate::Safe>>::new(self, 16)
    }
    #[doc = "Bit 18 - Set 1 to enable parl rx clock"]
    #[inline(always)]
    pub fn parl_clk_rx_en(&mut self) -> crate::BitWriter<'_, PARL_CLK_RX_CONF_SPEC> {
        <crate::BitWriter<'_, PARL_CLK_RX_CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Set 1 to reset parl rx module"]
    #[inline(always)]
    pub fn parl_rx_rst_en(&mut self) -> crate::BitWriter<'_, PARL_CLK_RX_CONF_SPEC> {
        <crate::BitWriter<'_, PARL_CLK_RX_CONF_SPEC>>::new(self, 19)
    }
}
#[doc = "`PARL_CLK_RX_CONF` register"]
pub struct PARL_CLK_RX_CONF_SPEC;
unsafe impl crate::RegisterSpec for PARL_CLK_RX_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
