#[doc = "Register `CACHE_L2_CACHE_SYNC_PRELOAD_EXCEPTION` reader"]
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
    #[doc = "Bits 10:11 - The value 2 is Only available which means preload size is error in L2-Cache."]
    #[inline(always)]
    pub fn cache_l2_cache_pld_err_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
}
#[doc = "`CACHE_L2_CACHE_SYNC_PRELOAD_EXCEPTION` register"]
pub struct CACHE_L2_CACHE_SYNC_PRELOAD_EXCEPTION_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_SYNC_PRELOAD_EXCEPTION_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
