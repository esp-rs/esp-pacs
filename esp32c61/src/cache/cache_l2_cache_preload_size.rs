#[doc = "Register `CACHE_L2_CACHE_PRELOAD_SIZE` reader"]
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
    #[doc = "Bits 0:15 - Those bits are used to configure the size of the first section of prelock on L2-Cache, which should be used together with L2_CACHE_PRELOAD_ADDR_REG"]
    #[inline(always)]
    pub fn cache_l2_cache_preload_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`CACHE_L2_CACHE_PRELOAD_SIZE` register"]
pub struct CACHE_L2_CACHE_PRELOAD_SIZE_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_PRELOAD_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
