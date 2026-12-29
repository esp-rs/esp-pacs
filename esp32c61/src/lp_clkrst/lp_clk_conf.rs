#[doc = "Register `LP_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the source of LP_SLOW_CLK. 0: RC_SLOW_CLK 1: XTAL32K_CLK 2: RC32K_CLK 3:OSC_SLOW_CLK\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SLOW_CLK_SEL {
    #[doc = "0: RC_SLOW_CLK."]
    RcSlow  = 0,
    #[doc = "1: XTAL32K_CLK."]
    Xtal32k = 1,
    #[doc = "3: OSC_SLOW_CLK."]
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
    #[doc = "OSC_SLOW_CLK."]
    #[inline(always)]
    pub fn is_osc_slow(&self) -> bool {
        *self == SLOW_CLK_SEL::OscSlow
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SLOW_CLK_SEL>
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
    #[doc = "OSC_SLOW_CLK."]
    #[inline(always)]
    pub fn osc_slow(self) -> &'a mut REG::W {
        self.variant(SLOW_CLK_SEL::OscSlow)
    }
}
#[doc = "configures the source of LP_FAST_CLK. 0: RC_FAST_CLK 1: XTAL_D2_CLK 2: XTAL_CLK\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FAST_CLK_SEL {
    #[doc = "0: RC_FAST_CLK."]
    RcFast = 0,
    #[doc = "1: XTAL_D2_CLK."]
    XtalD2 = 1,
    #[doc = "2: XTAL_CLK."]
    Xtal   = 2,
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
            1 => Some(FAST_CLK_SEL::XtalD2),
            2 => Some(FAST_CLK_SEL::Xtal),
            _ => None,
        }
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == FAST_CLK_SEL::RcFast
    }
    #[doc = "XTAL_D2_CLK."]
    #[inline(always)]
    pub fn is_xtal_d2(&self) -> bool {
        *self == FAST_CLK_SEL::XtalD2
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
    #[doc = "XTAL_D2_CLK."]
    #[inline(always)]
    pub fn xtal_d2(self) -> &'a mut REG::W {
        self.variant(FAST_CLK_SEL::XtalD2)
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
    #[doc = "Bits 0:1 - Configures the source of LP_SLOW_CLK. 0: RC_SLOW_CLK 1: XTAL32K_CLK 2: RC32K_CLK 3:OSC_SLOW_CLK"]
    #[inline(always)]
    pub fn slow_clk_sel(&self) -> crate::FieldReader<SLOW_CLK_SEL> {
        <crate::FieldReader<SLOW_CLK_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - configures the source of LP_FAST_CLK. 0: RC_FAST_CLK 1: XTAL_D2_CLK 2: XTAL_CLK"]
    #[inline(always)]
    pub fn fast_clk_sel(&self) -> crate::FieldReader<FAST_CLK_SEL> {
        <crate::FieldReader<FAST_CLK_SEL>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:11 - reserved"]
    #[inline(always)]
    pub fn lp_peri_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures the source of LP_SLOW_CLK. 0: RC_SLOW_CLK 1: XTAL32K_CLK 2: RC32K_CLK 3:OSC_SLOW_CLK"]
    #[inline(always)]
    pub fn slow_clk_sel(&mut self) -> crate::FieldWriter<'_, LP_CLK_CONF_SPEC, 2, SLOW_CLK_SEL> {
        <crate::FieldWriter<'_, LP_CLK_CONF_SPEC, 2, SLOW_CLK_SEL>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - configures the source of LP_FAST_CLK. 0: RC_FAST_CLK 1: XTAL_D2_CLK 2: XTAL_CLK"]
    #[inline(always)]
    pub fn fast_clk_sel(&mut self) -> crate::FieldWriter<'_, LP_CLK_CONF_SPEC, 2, FAST_CLK_SEL> {
        <crate::FieldWriter<'_, LP_CLK_CONF_SPEC, 2, FAST_CLK_SEL>>::new(self, 2)
    }
    #[doc = "Bits 4:11 - reserved"]
    #[inline(always)]
    pub fn lp_peri_div_num(&mut self) -> crate::FieldWriter<'_, LP_CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, LP_CLK_CONF_SPEC, 8>>::new(self, 4)
    }
}
#[doc = "`LP_CLK_CONF` register"]
pub struct LP_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for LP_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
