#[doc = "Register `CACHE_BLOCKSIZE_CONF` reader"]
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
    #[doc = "Bit 2 - The field is used to configureblocksize of DCache as 32 bytes. This field and all other fields within this register is onehot."]
    #[inline(always)]
    pub fn cache_blocksize_32(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "`CACHE_BLOCKSIZE_CONF` register"]
pub struct CACHE_BLOCKSIZE_CONF_SPEC;
unsafe impl crate::RegisterSpec for CACHE_BLOCKSIZE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
