#[doc = "Register `RTCCALICFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTCCALICFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Used to select the clock to be calibrated. 0: RTC_CLK. 1: RTC20M_D256_CLK. 2: XTAL32K_CLK.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RTC_CALI_CLK_SEL {
    #[doc = "0: RC_SLOW_CLK."]
    RcSlow    = 0,
    #[doc = "1: RC_FAST_D256_CLK."]
    RcFastDiv = 1,
    #[doc = "2: XTAL32K_CLK."]
    Xtal32k   = 2,
}
impl From<RTC_CALI_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: RTC_CALI_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RTC_CALI_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for RTC_CALI_CLK_SEL {}
impl crate::FieldReader<RTC_CALI_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RTC_CALI_CLK_SEL> {
        match self.bits {
            0 => Some(RTC_CALI_CLK_SEL::RcSlow),
            1 => Some(RTC_CALI_CLK_SEL::RcFastDiv),
            2 => Some(RTC_CALI_CLK_SEL::Xtal32k),
            _ => None,
        }
    }
    #[doc = "RC_SLOW_CLK."]
    #[inline(always)]
    pub fn is_rc_slow(&self) -> bool {
        *self == RTC_CALI_CLK_SEL::RcSlow
    }
    #[doc = "RC_FAST_D256_CLK."]
    #[inline(always)]
    pub fn is_rc_fast_div(&self) -> bool {
        *self == RTC_CALI_CLK_SEL::RcFastDiv
    }
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn is_xtal32k(&self) -> bool {
        *self == RTC_CALI_CLK_SEL::Xtal32k
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, RTC_CALI_CLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "RC_SLOW_CLK."]
    #[inline(always)]
    pub fn rc_slow(self) -> &'a mut REG::W {
        self.variant(RTC_CALI_CLK_SEL::RcSlow)
    }
    #[doc = "RC_FAST_D256_CLK."]
    #[inline(always)]
    pub fn rc_fast_div(self) -> &'a mut REG::W {
        self.variant(RTC_CALI_CLK_SEL::RcFastDiv)
    }
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn xtal32k(self) -> &'a mut REG::W {
        self.variant(RTC_CALI_CLK_SEL::Xtal32k)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 12 - When set, periodic calibration is enabled."]
    #[inline(always)]
    pub fn rtc_cali_start_cycling(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:14 - Used to select the clock to be calibrated. 0: RTC_CLK. 1: RTC20M_D256_CLK. 2: XTAL32K_CLK."]
    #[inline(always)]
    pub fn rtc_cali_clk_sel(&self) -> crate::FieldReader<RTC_CALI_CLK_SEL> {
        <crate::FieldReader<RTC_CALI_CLK_SEL>>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - Set this bit to mark the completion of calibration."]
    #[inline(always)]
    pub fn rtc_cali_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:30 - Calibration time, in cycles of the clock to be calibrated."]
    #[inline(always)]
    pub fn rtc_cali_max(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x7fff) as u16)
    }
    #[doc = "Bit 31 - Set this bit to starts calibration."]
    #[inline(always)]
    pub fn rtc_cali_start(&self) -> crate::BitReader {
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
    #[doc = "Bit 12 - When set, periodic calibration is enabled."]
    #[inline(always)]
    pub fn rtc_cali_start_cycling(&mut self) -> crate::BitWriter<'_, RTCCALICFG_SPEC> {
        <crate::BitWriter<'_, RTCCALICFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:14 - Used to select the clock to be calibrated. 0: RTC_CLK. 1: RTC20M_D256_CLK. 2: XTAL32K_CLK."]
    #[inline(always)]
    pub fn rtc_cali_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, RTCCALICFG_SPEC, 2, RTC_CALI_CLK_SEL> {
        <crate::FieldWriter<'_, RTCCALICFG_SPEC, 2, RTC_CALI_CLK_SEL>>::new(self, 13)
    }
    #[doc = "Bits 16:30 - Calibration time, in cycles of the clock to be calibrated."]
    #[inline(always)]
    pub fn rtc_cali_max(&mut self) -> crate::FieldWriter<'_, RTCCALICFG_SPEC, 15, u16> {
        <crate::FieldWriter<'_, RTCCALICFG_SPEC, 15, u16>>::new(self, 16)
    }
    #[doc = "Bit 31 - Set this bit to starts calibration."]
    #[inline(always)]
    pub fn rtc_cali_start(&mut self) -> crate::BitWriter<'_, RTCCALICFG_SPEC> {
        <crate::BitWriter<'_, RTCCALICFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`RTCCALICFG` register"]
pub struct RTCCALICFG_SPEC;
unsafe impl crate::RegisterSpec for RTCCALICFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_3000;
}
