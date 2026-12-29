#[doc = "Register `TSENS_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TSENS_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "set this field to select clock-source. 0(default): FOSC, 1: XTAL.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TSENS_CLK_SEL {
    #[doc = "0: RC_FAST_CLK."]
    RcFast = 0,
    #[doc = "1: XTAL_CLK."]
    Xtal   = 1,
}
impl From<TSENS_CLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: TSENS_CLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TSENS_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TSENS_CLK_SEL {
        match self.bits {
            false => TSENS_CLK_SEL::RcFast,
            true => TSENS_CLK_SEL::Xtal,
        }
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == TSENS_CLK_SEL::RcFast
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == TSENS_CLK_SEL::Xtal
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TSENS_CLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(TSENS_CLK_SEL::RcFast)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(TSENS_CLK_SEL::Xtal)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 20 - set this field to select clock-source. 0(default): FOSC, 1: XTAL."]
    #[inline(always)]
    pub fn tsens_clk_sel(&self) -> crate::BitReader<TSENS_CLK_SEL> {
        <crate::BitReader<TSENS_CLK_SEL>>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 22 - Set 1 to enable tsens clock"]
    #[inline(always)]
    pub fn tsens_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Set 0 to reset tsens module"]
    #[inline(always)]
    pub fn tsens_rst_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 20 - set this field to select clock-source. 0(default): FOSC, 1: XTAL."]
    #[inline(always)]
    pub fn tsens_clk_sel(&mut self) -> crate::BitWriter<'_, TSENS_CLK_CONF_SPEC, TSENS_CLK_SEL> {
        <crate::BitWriter<'_, TSENS_CLK_CONF_SPEC, TSENS_CLK_SEL>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable tsens clock"]
    #[inline(always)]
    pub fn tsens_clk_en(&mut self) -> crate::BitWriter<'_, TSENS_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, TSENS_CLK_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Set 0 to reset tsens module"]
    #[inline(always)]
    pub fn tsens_rst_en(&mut self) -> crate::BitWriter<'_, TSENS_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, TSENS_CLK_CONF_SPEC>>::new(self, 23)
    }
}
#[doc = "`TSENS_CLK_CONF` register"]
pub struct TSENS_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for TSENS_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0000;
}
