#[doc = "Register `CACHE_L2_CACHE_MISS_ACCESS_CTRL` reader"]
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
    #[doc = "Bit 5 - Set this bit as 1 to disable early restart of L2-Cache"]
    #[inline(always)]
    pub fn cache_l2_cache_miss_disable_access(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "`CACHE_L2_CACHE_MISS_ACCESS_CTRL` register"]
pub struct CACHE_L2_CACHE_MISS_ACCESS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_MISS_ACCESS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
