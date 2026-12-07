#[doc = "Register `PIXEL_TYPE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PIXEL_TYPE` writer"]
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
    #[doc = "Bits 0:3 - this field configures the raw pixel type. 0: rgb888, 1:rgb666, 2:rgb565, 8:yuv444, 9:yuv422, 10:yuv420, 12:gray"]
    #[inline(always)]
    pub fn raw_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - this field configures the pixel arrange type of dpi interface"]
    #[inline(always)]
    pub fn dpi_config(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - input data type, 0: not yuv, 1: yuv"]
    #[inline(always)]
    pub fn data_in_type(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:10 - this field configures the dpi pixel type. 0: rgb888, 1:rgb666, 2:rgb565"]
    #[inline(always)]
    pub fn dpi_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - this field configures the raw pixel type. 0: rgb888, 1:rgb666, 2:rgb565, 8:yuv444, 9:yuv422, 10:yuv420, 12:gray"]
    #[inline(always)]
    pub fn raw_type(&mut self) -> crate::FieldWriter<'_, PIXEL_TYPE_SPEC, 4> {
        <crate::FieldWriter<'_, PIXEL_TYPE_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:5 - this field configures the pixel arrange type of dpi interface"]
    #[inline(always)]
    pub fn dpi_config(&mut self) -> crate::FieldWriter<'_, PIXEL_TYPE_SPEC, 2> {
        <crate::FieldWriter<'_, PIXEL_TYPE_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 6 - input data type, 0: not yuv, 1: yuv"]
    #[inline(always)]
    pub fn data_in_type(&mut self) -> crate::BitWriter<'_, PIXEL_TYPE_SPEC> {
        <crate::BitWriter<'_, PIXEL_TYPE_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:10 - this field configures the dpi pixel type. 0: rgb888, 1:rgb666, 2:rgb565"]
    #[inline(always)]
    pub fn dpi_type(&mut self) -> crate::FieldWriter<'_, PIXEL_TYPE_SPEC, 4> {
        <crate::FieldWriter<'_, PIXEL_TYPE_SPEC, 4>>::new(self, 7)
    }
}
#[doc = "`PIXEL_TYPE` register"]
pub struct PIXEL_TYPE_SPEC;
unsafe impl crate::RegisterSpec for PIXEL_TYPE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
