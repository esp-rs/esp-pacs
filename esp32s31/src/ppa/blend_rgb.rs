#[doc = "Register `BLEND_RGB` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEND_RGB` writer"]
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
    #[doc = "Bits 0:7 - blue color for A4/A8 mode."]
    #[inline(always)]
    pub fn blend1_rx_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - green color for A4/A8 mode."]
    #[inline(always)]
    pub fn blend1_rx_g(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - red color for A4/A8 mode."]
    #[inline(always)]
    pub fn blend1_rx_r(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - blue color for A4/A8 mode."]
    #[inline(always)]
    pub fn blend1_rx_b(&mut self) -> crate::FieldWriter<'_, BLEND_RGB_SPEC, 8> {
        <crate::FieldWriter<'_, BLEND_RGB_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - green color for A4/A8 mode."]
    #[inline(always)]
    pub fn blend1_rx_g(&mut self) -> crate::FieldWriter<'_, BLEND_RGB_SPEC, 8> {
        <crate::FieldWriter<'_, BLEND_RGB_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - red color for A4/A8 mode."]
    #[inline(always)]
    pub fn blend1_rx_r(&mut self) -> crate::FieldWriter<'_, BLEND_RGB_SPEC, 8> {
        <crate::FieldWriter<'_, BLEND_RGB_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`BLEND_RGB` register"]
pub struct BLEND_RGB_SPEC;
unsafe impl crate::RegisterSpec for BLEND_RGB_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0080_8080;
}
