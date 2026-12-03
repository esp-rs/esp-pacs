#[doc = "Register `CACHE_L2_CACHE_PRELOCK_SCT_SIZE` reader"]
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
    #[doc = "Bits 0:15 - Those bits are used to configure the size of the first section of prelock on L2-Cache, which should be used together with L2_CACHE_PRELOCK_SCT0_ADDR_REG"]
    #[inline(always)]
    pub fn cache_l2_cache_prelock_sct0_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Those bits are used to configure the size of the second section of prelock on L2-Cache, which should be used together with L2_CACHE_PRELOCK_SCT1_ADDR_REG"]
    #[inline(always)]
    pub fn cache_l2_cache_prelock_sct1_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`CACHE_L2_CACHE_PRELOCK_SCT_SIZE` register"]
pub struct CACHE_L2_CACHE_PRELOCK_SCT_SIZE_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_PRELOCK_SCT_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0xffff_ffff;
}
