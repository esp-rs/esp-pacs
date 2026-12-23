#[doc = "Register `ROOT_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ROOT_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SLOW_CLK_SEL {
    #[doc = "0: RC_SLOW_CLK."]
    RcSlow  = 0,
    #[doc = "1: XTAL32K_CLK."]
    Xtal32k = 1,
    #[doc = "3: OSC_SLOW_CLK (external 32 kHz clock on XTAL_32K_N)."]
    OscSlow = 3,
}
impl From<SLOW_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SLOW_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SLOW_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SLOW_CLK_SEL {}
impl crate::FieldReader<SLOW_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SLOW_CLK_SEL> {
        match self.bits {
            0 => Some(SLOW_CLK_SEL::RcSlow),
            1 => Some(SLOW_CLK_SEL::Xtal32k),
            3 => Some(SLOW_CLK_SEL::OscSlow),
            _ => None,
        }
    }
    #[doc = "RC_SLOW_CLK."]
    #[inline(always)]
    pub fn is_rc_slow(&self) -> bool {
        *self == SLOW_CLK_SEL::RcSlow
    }
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn is_xtal32k(&self) -> bool {
        *self == SLOW_CLK_SEL::Xtal32k
    }
    #[doc = "OSC_SLOW_CLK (external 32 kHz clock on XTAL_32K_N)."]
    #[inline(always)]
    pub fn is_osc_slow(&self) -> bool {
        *self == SLOW_CLK_SEL::OscSlow
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, SLOW_CLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "RC_SLOW_CLK."]
    #[inline(always)]
    pub fn rc_slow(self) -> &'a mut REG::W {
        self.variant(SLOW_CLK_SEL::RcSlow)
    }
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn xtal32k(self) -> &'a mut REG::W {
        self.variant(SLOW_CLK_SEL::Xtal32k)
    }
    #[doc = "OSC_SLOW_CLK (external 32 kHz clock on XTAL_32K_N)."]
    #[inline(always)]
    pub fn osc_slow(self) -> &'a mut REG::W {
        self.variant(SLOW_CLK_SEL::OscSlow)
    }
}
#[doc = "need_des\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FAST_CLK_SEL {
    #[doc = "0: RC_FAST_CLK."]
    RcFast = 0,
    #[doc = "1: XTAL_CLK."]
    Xtal   = 1,
}
impl From<FAST_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: FAST_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FAST_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for FAST_CLK_SEL {}
impl crate::FieldReader<FAST_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FAST_CLK_SEL> {
        match self.bits {
            0 => Some(FAST_CLK_SEL::RcFast),
            1 => Some(FAST_CLK_SEL::Xtal),
            _ => None,
        }
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == FAST_CLK_SEL::RcFast
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == FAST_CLK_SEL::Xtal
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, FAST_CLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(FAST_CLK_SEL::RcFast)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(FAST_CLK_SEL::Xtal)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 23:25 - need_des"]
    #[inline(always)]
    pub fn slow_clk_sel(&self) -> crate::FieldReader<SLOW_CLK_SEL> {
        <crate::FieldReader<SLOW_CLK_SEL>>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bits 26:27 - need_des"]
    #[inline(always)]
    pub fn fast_clk_sel(&self) -> crate::FieldReader<FAST_CLK_SEL> {
        <crate::FieldReader<FAST_CLK_SEL>>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn pll80m_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn xtal_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn fosc_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn ana_sel_ref_pll8m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 23:25 - need_des"]
    #[inline(always)]
    pub fn slow_clk_sel(&mut self) -> crate::FieldWriter<'_, ROOT_CLK_CONF_SPEC, 3, SLOW_CLK_SEL> {
        <crate::FieldWriter<'_, ROOT_CLK_CONF_SPEC, 3, SLOW_CLK_SEL>>::new(self, 23)
    }
    #[doc = "Bits 26:27 - need_des"]
    #[inline(always)]
    pub fn fast_clk_sel(&mut self) -> crate::FieldWriter<'_, ROOT_CLK_CONF_SPEC, 2, FAST_CLK_SEL> {
        <crate::FieldWriter<'_, ROOT_CLK_CONF_SPEC, 2, FAST_CLK_SEL>>::new(self, 26)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn pll80m_clk_force_on(&mut self) -> crate::BitWriter<'_, ROOT_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ROOT_CLK_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn xtal_clk_force_on(&mut self) -> crate::BitWriter<'_, ROOT_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ROOT_CLK_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn fosc_clk_force_on(&mut self) -> crate::BitWriter<'_, ROOT_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ROOT_CLK_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn ana_sel_ref_pll8m(&mut self) -> crate::BitWriter<'_, ROOT_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ROOT_CLK_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`ROOT_CLK_CONF` register"]
pub struct ROOT_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for ROOT_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0400_0000;
}
