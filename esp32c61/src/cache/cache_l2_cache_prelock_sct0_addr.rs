#[doc = "Register `CACHE_L2_CACHE_PRELOCK_SCT0_ADDR` reader"]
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
    #[doc = "Bits 0:31 - Those bits are used to configure the start address of the first section of prelock on L2-Cache, which should be used together with L2_CACHE_PRELOCK_SCT0_SIZE_REG"]
    #[inline(always)]
    pub fn cache_l2_cache_prelock_sct0_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CACHE_L2_CACHE_PRELOCK_SCT0_ADDR` register"]
pub struct CACHE_L2_CACHE_PRELOCK_SCT0_ADDR_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_PRELOCK_SCT0_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
