#[doc = "Register `TOUCH_FILTER1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_FILTER1` writer"]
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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn touch_neg_noise_disupdate_baseline_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - need_des"]
    #[inline(always)]
    pub fn touch_hysteresis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:4 - need_des"]
    #[inline(always)]
    pub fn touch_neg_noise_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bits 5:6 - need_des"]
    #[inline(always)]
    pub fn touch_noise_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bits 7:8 - need_des"]
    #[inline(always)]
    pub fn touch_smooth_lvl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 9:12 - need_des"]
    #[inline(always)]
    pub fn touch_jitter_step(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x0f) as u8)
    }
    #[doc = "Bits 13:15 - need_des"]
    #[inline(always)]
    pub fn touch_filter_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn touch_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:20 - need_des"]
    #[inline(always)]
    pub fn touch_neg_noise_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x0f) as u8)
    }
    #[doc = "Bits 21:28 - need_des"]
    #[inline(always)]
    pub fn touch_approach_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0xff) as u8)
    }
    #[doc = "Bits 29:31 - need_des"]
    #[inline(always)]
    pub fn touch_debounce_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn touch_neg_noise_disupdate_baseline_en(
        &mut self,
    ) -> crate::BitWriter<'_, TOUCH_FILTER1_SPEC> {
        <crate::BitWriter<'_, TOUCH_FILTER1_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:2 - need_des"]
    #[inline(always)]
    pub fn touch_hysteresis(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 2>>::new(self, 1)
    }
    #[doc = "Bits 3:4 - need_des"]
    #[inline(always)]
    pub fn touch_neg_noise_thres(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 2>>::new(self, 3)
    }
    #[doc = "Bits 5:6 - need_des"]
    #[inline(always)]
    pub fn touch_noise_thres(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 2>>::new(self, 5)
    }
    #[doc = "Bits 7:8 - need_des"]
    #[inline(always)]
    pub fn touch_smooth_lvl(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 2>>::new(self, 7)
    }
    #[doc = "Bits 9:12 - need_des"]
    #[inline(always)]
    pub fn touch_jitter_step(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 4> {
        <crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 4>>::new(self, 9)
    }
    #[doc = "Bits 13:15 - need_des"]
    #[inline(always)]
    pub fn touch_filter_mode(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 3>>::new(self, 13)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn touch_filter_en(&mut self) -> crate::BitWriter<'_, TOUCH_FILTER1_SPEC> {
        <crate::BitWriter<'_, TOUCH_FILTER1_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:20 - need_des"]
    #[inline(always)]
    pub fn touch_neg_noise_limit(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 4> {
        <crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 4>>::new(self, 17)
    }
    #[doc = "Bits 21:28 - need_des"]
    #[inline(always)]
    pub fn touch_approach_limit(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 8> {
        <crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 8>>::new(self, 21)
    }
    #[doc = "Bits 29:31 - need_des"]
    #[inline(always)]
    pub fn touch_debounce_limit(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_FILTER1_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`TOUCH_FILTER1` register"]
pub struct TOUCH_FILTER1_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_FILTER1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6a0a_0200;
}
