#[doc = "Register `CACHE_AUTOLOAD_SCT2_SIZE` reader"]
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
    #[doc = "Bits 0:24 - Those bits are used to configure the size of the third section for autoload operation on L1-Cache. Note that it should be used together with L1_CACHE_AUTOLOAD_SCT2_ADDR and L1_CACHE_AUTOLOAD_SCT2_ENA."]
    #[inline(always)]
    pub fn cache_autoload_sct2_size(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x01ff_ffff)
    }
}
#[doc = "`CACHE_AUTOLOAD_SCT2_SIZE` register"]
pub struct CACHE_AUTOLOAD_SCT2_SIZE_SPEC;
unsafe impl crate::RegisterSpec for CACHE_AUTOLOAD_SCT2_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
