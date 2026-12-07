#[doc = "Register `CROP_X_CAPTURE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CROP_X_CAPTURE` writer"]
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
    #[doc = "Bits 0:11 - isp_crop capture col start index"]
    #[inline(always)]
    pub fn crop_x_start(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:23 - isp_crop capture col end index"]
    #[inline(always)]
    pub fn crop_x_end(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - isp_crop capture col start index"]
    #[inline(always)]
    pub fn crop_x_start(&mut self) -> crate::FieldWriter<'_, CROP_X_CAPTURE_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CROP_X_CAPTURE_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:23 - isp_crop capture col end index"]
    #[inline(always)]
    pub fn crop_x_end(&mut self) -> crate::FieldWriter<'_, CROP_X_CAPTURE_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CROP_X_CAPTURE_SPEC, 12, u16>>::new(self, 12)
    }
}
#[doc = "`CROP_X_CAPTURE` register"]
pub struct CROP_X_CAPTURE_SPEC;
unsafe impl crate::RegisterSpec for CROP_X_CAPTURE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
