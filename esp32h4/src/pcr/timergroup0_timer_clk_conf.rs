#[doc = "Register `TIMERGROUP0_TIMER_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMERGROUP0_TIMER_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the clock source of general-purpose timers in Timer Group 0.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TIMER_CLK_SEL {
    #[doc = "0: XTAL_CLK (32 MHz)."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F48M_CLK (48 MHz)."]
    PllF48m = 2,
}
impl From<TIMER_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: TIMER_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TIMER_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for TIMER_CLK_SEL {}
impl crate::FieldReader<TIMER_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TIMER_CLK_SEL> {
        match self.bits {
            0 => Some(TIMER_CLK_SEL::Xtal),
            1 => Some(TIMER_CLK_SEL::RcFast),
            2 => Some(TIMER_CLK_SEL::PllF48m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == TIMER_CLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == TIMER_CLK_SEL::RcFast
    }
    #[doc = "PLL_F48M_CLK (48 MHz)."]
    #[inline(always)]
    pub fn is_pll_f48m(&self) -> bool {
        *self == TIMER_CLK_SEL::PllF48m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, TIMER_CLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(TIMER_CLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(TIMER_CLK_SEL::RcFast)
    }
    #[doc = "PLL_F48M_CLK (48 MHz)."]
    #[inline(always)]
    pub fn pll_f48m(self) -> &'a mut REG::W {
        self.variant(TIMER_CLK_SEL::PllF48m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 20:21 - Configures the clock source of general-purpose timers in Timer Group 0.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn tg0_timer_clk_sel(&self) -> crate::FieldReader<TIMER_CLK_SEL> {
        <crate::FieldReader<TIMER_CLK_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable timer_group0 timer clock"]
    #[inline(always)]
    pub fn tg0_timer_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 20:21 - Configures the clock source of general-purpose timers in Timer Group 0.\\\\ 0 (default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn tg0_timer_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMERGROUP0_TIMER_CLK_CONF_SPEC, 2, TIMER_CLK_SEL> {
        <crate::FieldWriter<'_, TIMERGROUP0_TIMER_CLK_CONF_SPEC, 2, TIMER_CLK_SEL>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable timer_group0 timer clock"]
    #[inline(always)]
    pub fn tg0_timer_clk_en(&mut self) -> crate::BitWriter<'_, TIMERGROUP0_TIMER_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, TIMERGROUP0_TIMER_CLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`TIMERGROUP0_TIMER_CLK_CONF` register"]
pub struct TIMERGROUP0_TIMER_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for TIMERGROUP0_TIMER_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0000;
}
