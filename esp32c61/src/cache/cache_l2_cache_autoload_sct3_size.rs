#[doc = "Register `CACHE_L2_CACHE_AUTOLOAD_SCT3_SIZE` reader"]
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
    #[doc = "Bits 0:27 - Those bits are used to configure the size of the fourth section for autoload operation on L2-Cache. Note that it should be used together with L2_CACHE_AUTOLOAD_SCT3_ADDR and L2_CACHE_AUTOLOAD_SCT3_ENA."]
    #[inline(always)]
    pub fn cache_l2_cache_autoload_sct3_size(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
}
#[doc = "`CACHE_L2_CACHE_AUTOLOAD_SCT3_SIZE` register"]
pub struct CACHE_L2_CACHE_AUTOLOAD_SCT3_SIZE_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_AUTOLOAD_SCT3_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
