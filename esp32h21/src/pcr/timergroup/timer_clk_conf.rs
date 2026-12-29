#[doc = "Register `TIMER_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "set this field to select clock-source. 0(default): XTAL, 1: 80MHz, 2: FOSC, 3: reserved.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TIMER_CLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F48M_CLK."]
    PllF48m = 2,
    #[doc = "3: No clock source."]
    None    = 3,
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
    pub const fn variant(&self) -> TIMER_CLK_SEL {
        match self.bits {
            0 => TIMER_CLK_SEL::Xtal,
            1 => TIMER_CLK_SEL::RcFast,
            2 => TIMER_CLK_SEL::PllF48m,
            3 => TIMER_CLK_SEL::None,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == TIMER_CLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == TIMER_CLK_SEL::RcFast
    }
    #[doc = "PLL_F48M_CLK."]
    #[inline(always)]
    pub fn is_pll_f48m(&self) -> bool {
        *self == TIMER_CLK_SEL::PllF48m
    }
    #[doc = "No clock source."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == TIMER_CLK_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, TIMER_CLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(TIMER_CLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(TIMER_CLK_SEL::RcFast)
    }
    #[doc = "PLL_F48M_CLK."]
    #[inline(always)]
    pub fn pll_f48m(self) -> &'a mut REG::W {
        self.variant(TIMER_CLK_SEL::PllF48m)
    }
    #[doc = "No clock source."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(TIMER_CLK_SEL::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 20:21 - set this field to select clock-source. 0(default): XTAL, 1: 80MHz, 2: FOSC, 3: reserved."]
    #[inline(always)]
    pub fn timer_clk_sel(&self) -> crate::FieldReader<TIMER_CLK_SEL> {
        <crate::FieldReader<TIMER_CLK_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable timer_group0 timer clock"]
    #[inline(always)]
    pub fn timer_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 20:21 - set this field to select clock-source. 0(default): XTAL, 1: 80MHz, 2: FOSC, 3: reserved."]
    #[inline(always)]
    pub fn timer_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMER_CLK_CONF_SPEC, 2, TIMER_CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, TIMER_CLK_CONF_SPEC, 2, TIMER_CLK_SEL, crate::Safe>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable timer_group0 timer clock"]
    #[inline(always)]
    pub fn timer_clk_en(&mut self) -> crate::BitWriter<'_, TIMER_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, TIMER_CLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`TIMER_CLK_CONF` register"]
pub struct TIMER_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0000;
}
