#[doc = "Register `L1_DCACHE_AUTOLOAD_SCT3_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_DCACHE_AUTOLOAD_SCT3_SIZE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:27 - Those bits are used to configure the size of the fourth section for autoload operation on L1-DCache. Note that it should be used together with L1_DCACHE_AUTOLOAD_SCT3_ADDR and L1_DCACHE_AUTOLOAD_SCT3_ENA."]
    #[inline(always)]
    pub fn l1_dcache_autoload_sct3_size(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:27 - Those bits are used to configure the size of the fourth section for autoload operation on L1-DCache. Note that it should be used together with L1_DCACHE_AUTOLOAD_SCT3_ADDR and L1_DCACHE_AUTOLOAD_SCT3_ENA."]
    #[inline(always)]
    pub fn l1_dcache_autoload_sct3_size(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_DCACHE_AUTOLOAD_SCT3_SIZE_SPEC, 28, u32> {
        <crate::FieldWriter<'_, L1_DCACHE_AUTOLOAD_SCT3_SIZE_SPEC, 28, u32>>::new(self, 0)
    }
}
#[doc = "`L1_DCACHE_AUTOLOAD_SCT3_SIZE` register"]
pub struct L1_DCACHE_AUTOLOAD_SCT3_SIZE_SPEC;
unsafe impl crate::RegisterSpec for L1_DCACHE_AUTOLOAD_SCT3_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
