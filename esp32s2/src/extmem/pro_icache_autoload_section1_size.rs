#[doc = "Register `PRO_ICACHE_AUTOLOAD_SECTION1_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_ICACHE_AUTOLOAD_SECTION1_SIZE` writer"]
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
    #[doc = "Bits 0:23 - The bits are used to configure the length of the second section for conditional pre-load operation. It should be combined with pro_icache_autoload_sct1_ena."]
    #[inline(always)]
    pub fn pro_icache_autoload_sct1_size(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:23 - The bits are used to configure the length of the second section for conditional pre-load operation. It should be combined with pro_icache_autoload_sct1_ena."]
    #[inline(always)]
    pub fn pro_icache_autoload_sct1_size(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_ICACHE_AUTOLOAD_SECTION1_SIZE_SPEC, 24, u32> {
        <crate::FieldWriter<'_, PRO_ICACHE_AUTOLOAD_SECTION1_SIZE_SPEC, 24, u32>>::new(self, 0)
    }
}
#[doc = "`PRO_ICACHE_AUTOLOAD_SECTION1_SIZE` register"]
pub struct PRO_ICACHE_AUTOLOAD_SECTION1_SIZE_SPEC;
unsafe impl crate::RegisterSpec for PRO_ICACHE_AUTOLOAD_SECTION1_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000;
}
