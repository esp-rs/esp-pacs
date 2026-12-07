#[doc = "Register `ICACHE_BLOCKSIZE_CONF` reader"]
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
    #[doc = "Bit 3 - The field is used to configureblocksize of ICache as 64 bytes. This field and all other fields within this register is onehot."]
    #[inline(always)]
    pub fn icache_blocksize_64(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
#[doc = "`ICACHE_BLOCKSIZE_CONF` register"]
pub struct ICACHE_BLOCKSIZE_CONF_SPEC;
unsafe impl crate::RegisterSpec for ICACHE_BLOCKSIZE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
