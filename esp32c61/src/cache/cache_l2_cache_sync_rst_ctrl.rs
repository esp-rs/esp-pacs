#[doc = "Register `CACHE_L2_CACHE_SYNC_RST_CTRL` reader"]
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
    #[doc = "Bit 5 - set this bit to reset sync-logic inside L2-Cache. Recommend that this should only be used to initialize sync-logic when some fatal error of sync-logic occurs."]
    #[inline(always)]
    pub fn cache_l2_cache_sync_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "`CACHE_L2_CACHE_SYNC_RST_CTRL` register"]
pub struct CACHE_L2_CACHE_SYNC_RST_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_SYNC_RST_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
