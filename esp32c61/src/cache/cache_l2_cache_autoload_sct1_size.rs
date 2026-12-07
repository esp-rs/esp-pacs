#[doc = "Register `CACHE_L2_CACHE_AUTOLOAD_SCT1_SIZE` reader"]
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
    #[doc = "Bits 0:27 - Those bits are used to configure the size of the second section for autoload operation on L2-Cache. Note that it should be used together with L2_CACHE_AUTOLOAD_SCT1_ADDR and L2_CACHE_AUTOLOAD_SCT1_ENA."]
    #[inline(always)]
    pub fn cache_l2_cache_autoload_sct1_size(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
}
#[doc = "`CACHE_L2_CACHE_AUTOLOAD_SCT1_SIZE` register"]
pub struct CACHE_L2_CACHE_AUTOLOAD_SCT1_SIZE_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_AUTOLOAD_SCT1_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
