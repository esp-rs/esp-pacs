#[doc = "Register `CACHE_TAG_WAY_OBJECT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_TAG_WAY_OBJECT` writer"]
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
    #[doc = "Bits 0:2 - Set this bits to select which way of the tag-object will be accessed. 0: way0, 1: way1, 2: way2, 3: way3, .., 7: way7."]
    #[inline(always)]
    pub fn cache_tag_way_object(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Set this bits to select which way of the tag-object will be accessed. 0: way0, 1: way1, 2: way2, 3: way3, .., 7: way7."]
    #[inline(always)]
    pub fn cache_tag_way_object(&mut self) -> crate::FieldWriter<'_, CACHE_TAG_WAY_OBJECT_SPEC, 3> {
        <crate::FieldWriter<'_, CACHE_TAG_WAY_OBJECT_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`CACHE_TAG_WAY_OBJECT` register"]
pub struct CACHE_TAG_WAY_OBJECT_SPEC;
unsafe impl crate::RegisterSpec for CACHE_TAG_WAY_OBJECT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
