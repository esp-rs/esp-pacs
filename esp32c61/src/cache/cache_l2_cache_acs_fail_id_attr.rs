#[doc = "Register `CACHE_L2_CACHE_ACS_FAIL_ID_ATTR` reader"]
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
    #[doc = "Bits 0:15 - The register records the ID of fail-access when L1-Cache accesses L2-Cache."]
    #[inline(always)]
    pub fn cache_l2_cache_fail_id(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - The register records the attribution of fail-access when L1-Cache accesses L2-Cache due to cache accessing L1-Cache."]
    #[inline(always)]
    pub fn cache_l2_cache_fail_attr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`CACHE_L2_CACHE_ACS_FAIL_ID_ATTR` register"]
pub struct CACHE_L2_CACHE_ACS_FAIL_ID_ATTR_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_ACS_FAIL_ID_ATTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
