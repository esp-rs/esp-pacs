#[doc = "Register `CACHE_CACHESIZE_CONF` reader"]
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
    #[doc = "Bit 7 - The field is used to configure cachesize of DCache as 32k bytes. This field and all other fields within this register is onehot."]
    #[inline(always)]
    pub fn dcache_cachesize_32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
#[doc = "`CACHE_CACHESIZE_CONF` register"]
pub struct CACHE_CACHESIZE_CONF_SPEC;
unsafe impl crate::RegisterSpec for CACHE_CACHESIZE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
