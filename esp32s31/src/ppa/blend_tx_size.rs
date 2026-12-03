#[doc = "Register `BLEND_TX_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEND_TX_SIZE` writer"]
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
    #[doc = "Bits 0:13 - The horizontal width of image block that would be filled in fix pixel filling mode or blend mode. The unit is pixel. Must be even num when YUV422 or YUV420"]
    #[inline(always)]
    pub fn blend_hb(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 14:27 - The vertical width of image block that would be filled in fix pixel filling mode or blend mode. The unit is pixel. Must be even num when YUV420"]
    #[inline(always)]
    pub fn blend_vb(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - The horizontal width of image block that would be filled in fix pixel filling mode or blend mode. The unit is pixel. Must be even num when YUV422 or YUV420"]
    #[inline(always)]
    pub fn blend_hb(&mut self) -> crate::FieldWriter<'_, BLEND_TX_SIZE_SPEC, 14, u16> {
        <crate::FieldWriter<'_, BLEND_TX_SIZE_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bits 14:27 - The vertical width of image block that would be filled in fix pixel filling mode or blend mode. The unit is pixel. Must be even num when YUV420"]
    #[inline(always)]
    pub fn blend_vb(&mut self) -> crate::FieldWriter<'_, BLEND_TX_SIZE_SPEC, 14, u16> {
        <crate::FieldWriter<'_, BLEND_TX_SIZE_SPEC, 14, u16>>::new(self, 14)
    }
}
#[doc = "`BLEND_TX_SIZE` register"]
pub struct BLEND_TX_SIZE_SPEC;
unsafe impl crate::RegisterSpec for BLEND_TX_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
