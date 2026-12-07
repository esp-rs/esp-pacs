#[doc = "Register `CACHE_L2_CACHE_ACS_FAIL_CTRL` reader"]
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
    #[doc = "Bit 0 - The bit is used to configure l2 cache access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn cache_l2_cache_acs_fail_check_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`CACHE_L2_CACHE_ACS_FAIL_CTRL` register"]
pub struct CACHE_L2_CACHE_ACS_FAIL_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_ACS_FAIL_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
