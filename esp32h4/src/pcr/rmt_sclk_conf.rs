#[doc = "Register `RMT_SCLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RMT_SCLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the clock source of RMT.\\\\ 0: XTAL_CLK\\\\ 1 (default): RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SCLK_SEL {
    #[doc = "0: XTAL_CLK (32 MHz)."]
    Xtal   = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast = 1,
}
impl From<SCLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: SCLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SCLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SCLK_SEL {
        match self.bits {
            false => SCLK_SEL::Xtal,
            true => SCLK_SEL::RcFast,
        }
    }
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == SCLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == SCLK_SEL::RcFast
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SCLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(SCLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(SCLK_SEL::RcFast)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - The denominator of the frequency divider factor of the rmt function clock."]
    #[inline(always)]
    pub fn sclk_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - The numerator of the frequency divider factor of the rmt function clock."]
    #[inline(always)]
    pub fn sclk_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the rmt function clock."]
    #[inline(always)]
    pub fn sclk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bit 20 - Configures the clock source of RMT.\\\\ 0: XTAL_CLK\\\\ 1 (default): RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn sclk_sel(&self) -> crate::BitReader<SCLK_SEL> {
        <crate::BitReader<SCLK_SEL>>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set 1 to enable rmt function clock"]
    #[inline(always)]
    pub fn sclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - The denominator of the frequency divider factor of the rmt function clock."]
    #[inline(always)]
    pub fn sclk_div_a(&mut self) -> crate::FieldWriter<'_, RMT_SCLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, RMT_SCLK_CONF_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11 - The numerator of the frequency divider factor of the rmt function clock."]
    #[inline(always)]
    pub fn sclk_div_b(&mut self) -> crate::FieldWriter<'_, RMT_SCLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, RMT_SCLK_CONF_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:19 - The integral part of the frequency divider factor of the rmt function clock."]
    #[inline(always)]
    pub fn sclk_div_num(&mut self) -> crate::FieldWriter<'_, RMT_SCLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, RMT_SCLK_CONF_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bit 20 - Configures the clock source of RMT.\\\\ 0: XTAL_CLK\\\\ 1 (default): RC_FAST_CLK\\\\ 2: PLL_F80M_CLK\\\\"]
    #[inline(always)]
    pub fn sclk_sel(&mut self) -> crate::BitWriter<'_, RMT_SCLK_CONF_SPEC, SCLK_SEL> {
        <crate::BitWriter<'_, RMT_SCLK_CONF_SPEC, SCLK_SEL>>::new(self, 20)
    }
    #[doc = "Bit 21 - Set 1 to enable rmt function clock"]
    #[inline(always)]
    pub fn sclk_en(&mut self) -> crate::BitWriter<'_, RMT_SCLK_CONF_SPEC> {
        <crate::BitWriter<'_, RMT_SCLK_CONF_SPEC>>::new(self, 21)
    }
}
#[doc = "`RMT_SCLK_CONF` register"]
pub struct RMT_SCLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for RMT_SCLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0010_1000;
}
