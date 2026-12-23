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
#[doc = "0:rtc slow clock. 1:clk_8m, 2:xtal_32k.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RTC_CALI_CLK_SEL {
    #[doc = "0: RC_SLOW_CLK."]
    RcSlow = 0,
    #[doc = "1: RC_FAST_CLK_DIV32."]
    RcFast = 1,
    #[doc = "2: 32 kHz clock (XTAL32K_CLK or OSC_SLOW_CLK via PCR_CTRL_32K_CONF)."]
    Clk32k = 2,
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
            1 => Some(RTC_CALI_CLK_SEL::RcFast),
            2 => Some(RTC_CALI_CLK_SEL::Clk32k),
            _ => None,
        }
    }
    #[doc = "RC_SLOW_CLK."]
    #[inline(always)]
    pub fn is_rc_slow(&self) -> bool {
        *self == RTC_CALI_CLK_SEL::RcSlow
    }
    #[doc = "RC_FAST_CLK_DIV32."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == RTC_CALI_CLK_SEL::RcFast
    }
    #[doc = "32 kHz clock (XTAL32K_CLK or OSC_SLOW_CLK via PCR_CTRL_32K_CONF)."]
    #[inline(always)]
    pub fn is_clk32k(&self) -> bool {
        *self == RTC_CALI_CLK_SEL::Clk32k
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
    #[doc = "RC_FAST_CLK_DIV32."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(RTC_CALI_CLK_SEL::RcFast)
    }
    #[doc = "32 kHz clock (XTAL32K_CLK or OSC_SLOW_CLK via PCR_CTRL_32K_CONF)."]
    #[inline(always)]
    pub fn clk32k(self) -> &'a mut REG::W {
        self.variant(RTC_CALI_CLK_SEL::Clk32k)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 12 - 0: one-shot frequency calculation,1: periodic frequency calculation,"]
    #[inline(always)]
    pub fn rtc_cali_start_cycling(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:14 - 0:rtc slow clock. 1:clk_8m, 2:xtal_32k."]
    #[inline(always)]
    pub fn rtc_cali_clk_sel(&self) -> crate::FieldReader<RTC_CALI_CLK_SEL> {
        <crate::FieldReader<RTC_CALI_CLK_SEL>>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - indicate one-shot frequency calculation is done."]
    #[inline(always)]
    pub fn rtc_cali_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:30 - Configure the time to calculate RTC slow clock's frequency."]
    #[inline(always)]
    pub fn rtc_cali_max(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x7fff) as u16)
    }
    #[doc = "Bit 31 - Set this bit to start one-shot frequency calculation."]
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
    #[doc = "Bit 12 - 0: one-shot frequency calculation,1: periodic frequency calculation,"]
    #[inline(always)]
    pub fn rtc_cali_start_cycling(&mut self) -> crate::BitWriter<'_, RTCCALICFG_SPEC> {
        <crate::BitWriter<'_, RTCCALICFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:14 - 0:rtc slow clock. 1:clk_8m, 2:xtal_32k."]
    #[inline(always)]
    pub fn rtc_cali_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, RTCCALICFG_SPEC, 2, RTC_CALI_CLK_SEL> {
        <crate::FieldWriter<'_, RTCCALICFG_SPEC, 2, RTC_CALI_CLK_SEL>>::new(self, 13)
    }
    #[doc = "Bits 16:30 - Configure the time to calculate RTC slow clock's frequency."]
    #[inline(always)]
    pub fn rtc_cali_max(&mut self) -> crate::FieldWriter<'_, RTCCALICFG_SPEC, 15, u16> {
        <crate::FieldWriter<'_, RTCCALICFG_SPEC, 15, u16>>::new(self, 16)
    }
    #[doc = "Bit 31 - Set this bit to start one-shot frequency calculation."]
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
    const RESET_VALUE: u32 = 0x0001_1000;
}
