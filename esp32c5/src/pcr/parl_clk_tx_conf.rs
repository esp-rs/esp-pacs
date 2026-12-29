#[doc = "Register `PARL_CLK_TX_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PARL_CLK_TX_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the clock source of Paraller IO RX\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F240M_CLK\\\\ 3: Use the clock from chip pin\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PARL_CLK_TX_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast   = 1,
    #[doc = "2: PLL_F240M_CLK."]
    PllF240m = 2,
    #[doc = "3: External clock from chip pin."]
    Pad      = 3,
}
impl From<PARL_CLK_TX_SEL> for u8 {
    #[inline(always)]
    fn from(variant: PARL_CLK_TX_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PARL_CLK_TX_SEL {
    type Ux = u8;
}
impl crate::IsEnum for PARL_CLK_TX_SEL {}
impl crate::FieldReader<PARL_CLK_TX_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PARL_CLK_TX_SEL {
        match self.bits {
            0 => PARL_CLK_TX_SEL::Xtal,
            1 => PARL_CLK_TX_SEL::RcFast,
            2 => PARL_CLK_TX_SEL::PllF240m,
            3 => PARL_CLK_TX_SEL::Pad,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == PARL_CLK_TX_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == PARL_CLK_TX_SEL::RcFast
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn is_pll_f240m(&self) -> bool {
        *self == PARL_CLK_TX_SEL::PllF240m
    }
    #[doc = "External clock from chip pin."]
    #[inline(always)]
    pub fn is_pad(&self) -> bool {
        *self == PARL_CLK_TX_SEL::Pad
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, PARL_CLK_TX_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(PARL_CLK_TX_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(PARL_CLK_TX_SEL::RcFast)
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn pll_f240m(self) -> &'a mut REG::W {
        self.variant(PARL_CLK_TX_SEL::PllF240m)
    }
    #[doc = "External clock from chip pin."]
    #[inline(always)]
    pub fn pad(self) -> &'a mut REG::W {
        self.variant(PARL_CLK_TX_SEL::Pad)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:15 - The integral part of the frequency divider factor of the parl tx clock."]
    #[inline(always)]
    pub fn parl_clk_tx_div_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:17 - Configures the clock source of Paraller IO RX\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F240M_CLK\\\\ 3: Use the clock from chip pin\\\\"]
    #[inline(always)]
    pub fn parl_clk_tx_sel(&self) -> crate::FieldReader<PARL_CLK_TX_SEL> {
        <crate::FieldReader<PARL_CLK_TX_SEL>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18 - Set 1 to enable parl tx clock"]
    #[inline(always)]
    pub fn parl_clk_tx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Set 0 to reset parl tx module"]
    #[inline(always)]
    pub fn parl_tx_rst_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:15 - The integral part of the frequency divider factor of the parl tx clock."]
    #[inline(always)]
    pub fn parl_clk_tx_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, PARL_CLK_TX_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, PARL_CLK_TX_CONF_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:17 - Configures the clock source of Paraller IO RX\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F240M_CLK\\\\ 3: Use the clock from chip pin\\\\"]
    #[inline(always)]
    pub fn parl_clk_tx_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PARL_CLK_TX_CONF_SPEC, 2, PARL_CLK_TX_SEL, crate::Safe> {
        <crate::FieldWriter<'_, PARL_CLK_TX_CONF_SPEC, 2, PARL_CLK_TX_SEL, crate::Safe>>::new(
            self, 16,
        )
    }
    #[doc = "Bit 18 - Set 1 to enable parl tx clock"]
    #[inline(always)]
    pub fn parl_clk_tx_en(&mut self) -> crate::BitWriter<'_, PARL_CLK_TX_CONF_SPEC> {
        <crate::BitWriter<'_, PARL_CLK_TX_CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Set 0 to reset parl tx module"]
    #[inline(always)]
    pub fn parl_tx_rst_en(&mut self) -> crate::BitWriter<'_, PARL_CLK_TX_CONF_SPEC> {
        <crate::BitWriter<'_, PARL_CLK_TX_CONF_SPEC>>::new(self, 19)
    }
}
#[doc = "`PARL_CLK_TX_CONF` register"]
pub struct PARL_CLK_TX_CONF_SPEC;
unsafe impl crate::RegisterSpec for PARL_CLK_TX_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
