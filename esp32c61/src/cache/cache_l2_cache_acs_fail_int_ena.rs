#[doc = "Register `CACHE_L2_CACHE_ACS_FAIL_INT_ENA` reader"]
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
    #[doc = "Bit 5 - The bit is used to enable interrupt of access fail that occurs in L2-Cache due to l1 cache accesses L2-Cache."]
    #[inline(always)]
    pub fn cache_l2_cache_fail_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "`CACHE_L2_CACHE_ACS_FAIL_INT_ENA` register"]
pub struct CACHE_L2_CACHE_ACS_FAIL_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_ACS_FAIL_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
