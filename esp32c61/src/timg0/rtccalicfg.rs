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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 12 - Configures the frequency calculation mode. \\\\ 0: one-shot frequency calculation \\\\ 1: periodic frequency calculation \\\\"]
    #[inline(always)]
    pub fn rtc_cali_start_cycling(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:14 - Configures to select the clock to be calibrated\\\\ 0: RTC_SLOW_CLK\\\\ 1: RC_FAST_DIV_CLK\\\\ 2: XTAL32K_CLK\\\\"]
    #[inline(always)]
    pub fn rtc_cali_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - Represents whether one-shot frequency calculation is done.\\\\ 0: Not done \\\\ 1: Done \\\\"]
    #[inline(always)]
    pub fn rtc_cali_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:30 - Configures the time to calculate RTC slow clock's frequency. \\\\ Measurement unit: XTAL_CLK \\\\"]
    #[inline(always)]
    pub fn rtc_cali_max(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x7fff) as u16)
    }
    #[doc = "Bit 31 - Configures whether to enable one-shot frequency calculation. \\\\ 0: Disable \\\\ 1: Enable \\\\"]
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
    #[doc = "Bit 12 - Configures the frequency calculation mode. \\\\ 0: one-shot frequency calculation \\\\ 1: periodic frequency calculation \\\\"]
    #[inline(always)]
    pub fn rtc_cali_start_cycling(&mut self) -> crate::BitWriter<'_, RTCCALICFG_SPEC> {
        <crate::BitWriter<'_, RTCCALICFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:14 - Configures to select the clock to be calibrated\\\\ 0: RTC_SLOW_CLK\\\\ 1: RC_FAST_DIV_CLK\\\\ 2: XTAL32K_CLK\\\\"]
    #[inline(always)]
    pub fn rtc_cali_clk_sel(&mut self) -> crate::FieldWriter<'_, RTCCALICFG_SPEC, 2> {
        <crate::FieldWriter<'_, RTCCALICFG_SPEC, 2>>::new(self, 13)
    }
    #[doc = "Bits 16:30 - Configures the time to calculate RTC slow clock's frequency. \\\\ Measurement unit: XTAL_CLK \\\\"]
    #[inline(always)]
    pub fn rtc_cali_max(&mut self) -> crate::FieldWriter<'_, RTCCALICFG_SPEC, 15, u16> {
        <crate::FieldWriter<'_, RTCCALICFG_SPEC, 15, u16>>::new(self, 16)
    }
    #[doc = "Bit 31 - Configures whether to enable one-shot frequency calculation. \\\\ 0: Disable \\\\ 1: Enable \\\\"]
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
