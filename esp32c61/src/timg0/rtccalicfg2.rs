#[doc = "Register `RTCCALICFG2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTCCALICFG2` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Represents whether RTC frequency calculation is timeout. \\\\ 0: No timeout \\\\ 1: Timeout \\\\"]
    #[inline(always)]
    pub fn rtc_cali_timeout(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 3:6 - Configures the cycles that reset frequency calculation timeout. \\\\ Measurement unit: XTAL_CLK \\\\"]
    #[inline(always)]
    pub fn rtc_cali_timeout_rst_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bits 7:31 - Configures the threshold value for the RTC frequency calculation timer. If the timer's value exceeds this threshold, a timeout is triggered.\\\\ Measurement unit: XTAL_CLK \\\\"]
    #[inline(always)]
    pub fn rtc_cali_timeout_thres(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 7) & 0x01ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 3:6 - Configures the cycles that reset frequency calculation timeout. \\\\ Measurement unit: XTAL_CLK \\\\"]
    #[inline(always)]
    pub fn rtc_cali_timeout_rst_cnt(&mut self) -> crate::FieldWriter<'_, RTCCALICFG2_SPEC, 4> {
        <crate::FieldWriter<'_, RTCCALICFG2_SPEC, 4>>::new(self, 3)
    }
    #[doc = "Bits 7:31 - Configures the threshold value for the RTC frequency calculation timer. If the timer's value exceeds this threshold, a timeout is triggered.\\\\ Measurement unit: XTAL_CLK \\\\"]
    #[inline(always)]
    pub fn rtc_cali_timeout_thres(&mut self) -> crate::FieldWriter<'_, RTCCALICFG2_SPEC, 25, u32> {
        <crate::FieldWriter<'_, RTCCALICFG2_SPEC, 25, u32>>::new(self, 7)
    }
}
#[doc = "`RTCCALICFG2` register"]
pub struct RTCCALICFG2_SPEC;
unsafe impl crate::RegisterSpec for RTCCALICFG2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ff98;
}
