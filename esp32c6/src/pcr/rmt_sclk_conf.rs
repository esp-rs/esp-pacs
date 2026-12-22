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
#[doc = "set this field to select clock-source. 0: do not select anyone clock, 1(default): 80MHz, 2: FOSC, 3: XTAL.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SCLK_SEL {
    #[doc = "0: No clock selected."]
    None    = 0,
    #[doc = "1: PLL_F80M_CLK."]
    PllF80m = 1,
    #[doc = "2: RC_FAST_CLK."]
    RcFast  = 2,
    #[doc = "3: XTAL_CLK."]
    Xtal    = 3,
}
impl From<SCLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SCLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SCLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SCLK_SEL {}
impl crate::FieldReader<SCLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SCLK_SEL {
        match self.bits {
            0 => SCLK_SEL::None,
            1 => SCLK_SEL::PllF80m,
            2 => SCLK_SEL::RcFast,
            3 => SCLK_SEL::Xtal,
            _ => unreachable!(),
        }
    }
    #[doc = "No clock selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == SCLK_SEL::None
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == SCLK_SEL::PllF80m
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == SCLK_SEL::RcFast
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == SCLK_SEL::Xtal
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SCLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No clock selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(SCLK_SEL::None)
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(SCLK_SEL::PllF80m)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(SCLK_SEL::RcFast)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(SCLK_SEL::Xtal)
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
    #[doc = "Bits 20:21 - set this field to select clock-source. 0: do not select anyone clock, 1(default): 80MHz, 2: FOSC, 3: XTAL."]
    #[inline(always)]
    pub fn sclk_sel(&self) -> crate::FieldReader<SCLK_SEL> {
        <crate::FieldReader<SCLK_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable rmt function clock"]
    #[inline(always)]
    pub fn sclk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 20:21 - set this field to select clock-source. 0: do not select anyone clock, 1(default): 80MHz, 2: FOSC, 3: XTAL."]
    #[inline(always)]
    pub fn sclk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, RMT_SCLK_CONF_SPEC, 2, SCLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, RMT_SCLK_CONF_SPEC, 2, SCLK_SEL, crate::Safe>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable rmt function clock"]
    #[inline(always)]
    pub fn sclk_en(&mut self) -> crate::BitWriter<'_, RMT_SCLK_CONF_SPEC> {
        <crate::BitWriter<'_, RMT_SCLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`RMT_SCLK_CONF` register"]
pub struct RMT_SCLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for RMT_SCLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0050_1000;
}
