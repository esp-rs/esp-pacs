#[doc = "Register `CACHE_L2_CACHE_SYNC_PRELOAD_INT_ST` reader"]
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
    #[doc = "Bit 5 - The bit indicates the status of the interrupt that occurs only when L2-Cache preload-operation is done."]
    #[inline(always)]
    pub fn cache_l2_cache_pld_done_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 12 - The bit indicates the status of the interrupt of L2-Cache preload-operation error."]
    #[inline(always)]
    pub fn cache_l2_cache_pld_err_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
#[doc = "`CACHE_L2_CACHE_SYNC_PRELOAD_INT_ST` register"]
pub struct CACHE_L2_CACHE_SYNC_PRELOAD_INT_ST_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_SYNC_PRELOAD_INT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
