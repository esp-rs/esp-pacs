#[doc = "Register `ICACHE_CACHESIZE_CONF` reader"]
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
    #[doc = "Bit 4 - The field is used to configure cachesize of ICache as 4k bytes. This field and all other fields within this register is onehot."]
    #[inline(always)]
    pub fn icache_cachesize_4k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
#[doc = "`ICACHE_CACHESIZE_CONF` register"]
pub struct ICACHE_CACHESIZE_CONF_SPEC;
unsafe impl crate::RegisterSpec for ICACHE_CACHESIZE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
