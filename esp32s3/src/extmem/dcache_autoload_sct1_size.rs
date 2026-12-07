#[doc = "Register `DCACHE_AUTOLOAD_SCT1_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DCACHE_AUTOLOAD_SCT1_SIZE` writer"]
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
    #[doc = "Bits 0:26 - The bits are used to configure the length of the second section for autoload operation. It should be combined with dcache_autoload_sct1_ena."]
    #[inline(always)]
    pub fn dcache_autoload_sct1_size(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x07ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:26 - The bits are used to configure the length of the second section for autoload operation. It should be combined with dcache_autoload_sct1_ena."]
    #[inline(always)]
    pub fn dcache_autoload_sct1_size(
        &mut self,
    ) -> crate::FieldWriter<'_, DCACHE_AUTOLOAD_SCT1_SIZE_SPEC, 27, u32> {
        <crate::FieldWriter<'_, DCACHE_AUTOLOAD_SCT1_SIZE_SPEC, 27, u32>>::new(self, 0)
    }
}
#[doc = "`DCACHE_AUTOLOAD_SCT1_SIZE` register"]
pub struct DCACHE_AUTOLOAD_SCT1_SIZE_SPEC;
unsafe impl crate::RegisterSpec for DCACHE_AUTOLOAD_SCT1_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
