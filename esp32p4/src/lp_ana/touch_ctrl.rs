#[doc = "Register `TOUCH_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_CTRL` writer"]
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
    #[doc = "Bits 0:1 - Configure the frequency point for software to update the baseline"]
    #[inline(always)]
    pub fn touch_update_baseline_freq_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:5 - Configure the channel for software to update the baseline."]
    #[inline(always)]
    pub fn touch_update_baseline_pad_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x0f) as u8)
    }
    #[doc = "Bits 6:7 - Configure the number of hit frequency points that need to be determined for touch in frequency hopping mode."]
    #[inline(always)]
    pub fn freq_scan_cnt_rise(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configure the frequency point for software to update the baseline"]
    #[inline(always)]
    pub fn touch_update_baseline_freq_sel(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CTRL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:5 - Configure the channel for software to update the baseline."]
    #[inline(always)]
    pub fn touch_update_baseline_pad_sel(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, TOUCH_CTRL_SPEC, 4>>::new(self, 2)
    }
    #[doc = "Bits 6:7 - Configure the number of hit frequency points that need to be determined for touch in frequency hopping mode."]
    #[inline(always)]
    pub fn freq_scan_cnt_rise(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CTRL_SPEC, 2>>::new(self, 6)
    }
}
#[doc = "`TOUCH_CTRL` register"]
pub struct TOUCH_CTRL_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x40;
}
