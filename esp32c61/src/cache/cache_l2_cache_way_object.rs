#[doc = "Register `CACHE_L2_CACHE_WAY_OBJECT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Set this bits to select which way of the tag-object will be accessed. 0: way0, 1: way1, 2: way2, 3: way3, ?, 7: way7."]
    #[inline(always)]
    pub fn cache_l2_cache_way_object(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
#[doc = "`CACHE_L2_CACHE_WAY_OBJECT` register"]
pub struct CACHE_L2_CACHE_WAY_OBJECT_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_WAY_OBJECT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
