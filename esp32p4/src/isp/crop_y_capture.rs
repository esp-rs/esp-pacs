#[doc = "Register `CROP_Y_CAPTURE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CROP_Y_CAPTURE` writer"]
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
    #[doc = "Bits 0:11 - isp_crop capture row start index"]
    #[inline(always)]
    pub fn crop_y_start(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:23 - isp_crop capture row end index"]
    #[inline(always)]
    pub fn crop_y_end(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:11 - isp_crop capture row start index"]
    #[inline(always)]
    pub fn crop_y_start(&mut self) -> crate::FieldWriter<'_, CROP_Y_CAPTURE_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CROP_Y_CAPTURE_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:23 - isp_crop capture row end index"]
    #[inline(always)]
    pub fn crop_y_end(&mut self) -> crate::FieldWriter<'_, CROP_Y_CAPTURE_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CROP_Y_CAPTURE_SPEC, 12, u16>>::new(self, 12)
    }
}
#[doc = "`CROP_Y_CAPTURE` register"]
pub struct CROP_Y_CAPTURE_SPEC;
unsafe impl crate::RegisterSpec for CROP_Y_CAPTURE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
