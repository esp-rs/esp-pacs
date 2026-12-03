#[doc = "Register `GLITCH_FILTER_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GLITCH_FILTER_CH%s` writer"]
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
    #[doc = "Bit 0 - Glitch Filter channel enable bit."]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:6 - Glitch Filter input io number."]
    #[inline(always)]
    pub fn input_io_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x3f) as u8)
    }
    #[doc = "Bits 7:12 - Glitch Filter window threshold."]
    #[inline(always)]
    pub fn window_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x3f) as u8)
    }
    #[doc = "Bits 13:18 - Glitch Filter window width."]
    #[inline(always)]
    pub fn window_width(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Glitch Filter channel enable bit."]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, GLITCH_FILTER_CH_SPEC> {
        <crate::BitWriter<'_, GLITCH_FILTER_CH_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:6 - Glitch Filter input io number."]
    #[inline(always)]
    pub fn input_io_num(&mut self) -> crate::FieldWriter<'_, GLITCH_FILTER_CH_SPEC, 6> {
        <crate::FieldWriter<'_, GLITCH_FILTER_CH_SPEC, 6>>::new(self, 1)
    }
    #[doc = "Bits 7:12 - Glitch Filter window threshold."]
    #[inline(always)]
    pub fn window_thres(&mut self) -> crate::FieldWriter<'_, GLITCH_FILTER_CH_SPEC, 6> {
        <crate::FieldWriter<'_, GLITCH_FILTER_CH_SPEC, 6>>::new(self, 7)
    }
    #[doc = "Bits 13:18 - Glitch Filter window width."]
    #[inline(always)]
    pub fn window_width(&mut self) -> crate::FieldWriter<'_, GLITCH_FILTER_CH_SPEC, 6> {
        <crate::FieldWriter<'_, GLITCH_FILTER_CH_SPEC, 6>>::new(self, 13)
    }
}
#[doc = "`GLITCH_FILTER_CH%s` register"]
pub struct GLITCH_FILTER_CH_SPEC;
unsafe impl crate::RegisterSpec for GLITCH_FILTER_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
