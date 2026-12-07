#[doc = "Register `SHARP_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SHARP_CTRL0` writer"]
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
    #[doc = "Bits 0:7 - this field configures sharpen threshold for detail"]
    #[inline(always)]
    pub fn sharp_threshold_low(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures sharpen threshold for edge"]
    #[inline(always)]
    pub fn sharp_threshold_high(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures sharpen amount for detail"]
    #[inline(always)]
    pub fn sharp_amount_low(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures sharpen amount for edge"]
    #[inline(always)]
    pub fn sharp_amount_high(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - this field configures sharpen threshold for detail"]
    #[inline(always)]
    pub fn sharp_threshold_low(&mut self) -> crate::FieldWriter<'_, SHARP_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, SHARP_CTRL0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures sharpen threshold for edge"]
    #[inline(always)]
    pub fn sharp_threshold_high(&mut self) -> crate::FieldWriter<'_, SHARP_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, SHARP_CTRL0_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures sharpen amount for detail"]
    #[inline(always)]
    pub fn sharp_amount_low(&mut self) -> crate::FieldWriter<'_, SHARP_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, SHARP_CTRL0_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - this field configures sharpen amount for edge"]
    #[inline(always)]
    pub fn sharp_amount_high(&mut self) -> crate::FieldWriter<'_, SHARP_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, SHARP_CTRL0_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`SHARP_CTRL0` register"]
pub struct SHARP_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for SHARP_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
