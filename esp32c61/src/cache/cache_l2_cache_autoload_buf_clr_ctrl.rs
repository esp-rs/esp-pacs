#[doc = "Register `CACHE_L2_CACHE_AUTOLOAD_BUF_CLR_CTRL` reader"]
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
    #[doc = "Bit 5 - set this bit to clear autoload-buffer inside L2-Cache. If this bit is active, autoload will not work in L2-Cache. This bit should not be active when autoload works in L2-Cache."]
    #[inline(always)]
    pub fn cache_l2_cache_ald_buf_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "`CACHE_L2_CACHE_AUTOLOAD_BUF_CLR_CTRL` register"]
pub struct CACHE_L2_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
