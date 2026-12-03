#[doc = "Register `RGB2GRAY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RGB2GRAY` writer"]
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
    #[doc = "Bits 0:7 - Configures the b parameter for rgb2gray"]
    #[inline(always)]
    pub fn b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Configures the g parameter for rgb2gray"]
    #[inline(always)]
    pub fn g(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Configures the r parameter for rgb2gray"]
    #[inline(always)]
    pub fn r(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - Configures the b parameter for rgb2gray"]
    #[inline(always)]
    pub fn b(&mut self) -> crate::FieldWriter<'_, RGB2GRAY_SPEC, 8> {
        <crate::FieldWriter<'_, RGB2GRAY_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Configures the g parameter for rgb2gray"]
    #[inline(always)]
    pub fn g(&mut self) -> crate::FieldWriter<'_, RGB2GRAY_SPEC, 8> {
        <crate::FieldWriter<'_, RGB2GRAY_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Configures the r parameter for rgb2gray"]
    #[inline(always)]
    pub fn r(&mut self) -> crate::FieldWriter<'_, RGB2GRAY_SPEC, 8> {
        <crate::FieldWriter<'_, RGB2GRAY_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`RGB2GRAY` register"]
pub struct RGB2GRAY_SPEC;
unsafe impl crate::RegisterSpec for RGB2GRAY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0055_5655;
}
