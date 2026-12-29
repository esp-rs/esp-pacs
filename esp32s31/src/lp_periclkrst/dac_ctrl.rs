#[doc = "Register `DAC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DAC_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LP_FAST_OR_XTAL_CLK_SEL {
    #[doc = "0: RTC_FAST_CLK (LP_FAST_CLK)."]
    RtcFast = 0,
    #[doc = "1: XTAL_CLK."]
    Xtal    = 1,
}
impl From<LP_FAST_OR_XTAL_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: LP_FAST_OR_XTAL_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LP_FAST_OR_XTAL_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for LP_FAST_OR_XTAL_CLK_SEL {}
impl crate::FieldReader<LP_FAST_OR_XTAL_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LP_FAST_OR_XTAL_CLK_SEL> {
        match self.bits {
            0 => Some(LP_FAST_OR_XTAL_CLK_SEL::RtcFast),
            1 => Some(LP_FAST_OR_XTAL_CLK_SEL::Xtal),
            _ => None,
        }
    }
    #[doc = "RTC_FAST_CLK (LP_FAST_CLK)."]
    #[inline(always)]
    pub fn is_rtc_fast(&self) -> bool {
        *self == LP_FAST_OR_XTAL_CLK_SEL::RtcFast
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == LP_FAST_OR_XTAL_CLK_SEL::Xtal
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, LP_FAST_OR_XTAL_CLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "RTC_FAST_CLK (LP_FAST_CLK)."]
    #[inline(always)]
    pub fn rtc_fast(self) -> &'a mut REG::W {
        self.variant(LP_FAST_OR_XTAL_CLK_SEL::RtcFast)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(LP_FAST_OR_XTAL_CLK_SEL::Xtal)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn lp_dac_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn lp_dac_clk_sel(&self) -> crate::FieldReader<LP_FAST_OR_XTAL_CLK_SEL> {
        <crate::FieldReader<LP_FAST_OR_XTAL_CLK_SEL>>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_dac_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_dac_rst_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn lp_dac_div_num(&mut self) -> crate::FieldWriter<'_, DAC_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, DAC_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn lp_dac_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, DAC_CTRL_SPEC, 2, LP_FAST_OR_XTAL_CLK_SEL> {
        <crate::FieldWriter<'_, DAC_CTRL_SPEC, 2, LP_FAST_OR_XTAL_CLK_SEL>>::new(self, 28)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_dac_clk_en(&mut self) -> crate::BitWriter<'_, DAC_CTRL_SPEC> {
        <crate::BitWriter<'_, DAC_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_dac_rst_en(&mut self) -> crate::BitWriter<'_, DAC_CTRL_SPEC> {
        <crate::BitWriter<'_, DAC_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`DAC_CTRL` register"]
pub struct DAC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DAC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
