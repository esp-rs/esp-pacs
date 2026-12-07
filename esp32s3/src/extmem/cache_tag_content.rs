#[doc = "Register `CACHE_TAG_CONTENT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_TAG_CONTENT` writer"]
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
    #[doc = "Bits 0:31 - This is a constant place where we can write data to or read data from the tag memory on the specified cache."]
    #[inline(always)]
    pub fn cache_tag_content(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - This is a constant place where we can write data to or read data from the tag memory on the specified cache."]
    #[inline(always)]
    pub fn cache_tag_content(&mut self) -> crate::FieldWriter<'_, CACHE_TAG_CONTENT_SPEC, 32, u32> {
        <crate::FieldWriter<'_, CACHE_TAG_CONTENT_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`CACHE_TAG_CONTENT` register"]
pub struct CACHE_TAG_CONTENT_SPEC;
unsafe impl crate::RegisterSpec for CACHE_TAG_CONTENT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
