#[doc = "Register `PRO_ICACHE_MEM_SYNC1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_ICACHE_MEM_SYNC1` writer"]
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
    #[doc = "Bits 0:18 - The bits are used to configure the length for invalidate, flush, clean, lock and unlock operations. The manual operations will be issued if it is validate. The auto operations will be issued if it is invalidate. It should be combined with PRO_ICACHE_MEM_SYNC0."]
    #[inline(always)]
    pub fn pro_icache_memsync_size(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0007_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:18 - The bits are used to configure the length for invalidate, flush, clean, lock and unlock operations. The manual operations will be issued if it is validate. The auto operations will be issued if it is invalidate. It should be combined with PRO_ICACHE_MEM_SYNC0."]
    #[inline(always)]
    pub fn pro_icache_memsync_size(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_ICACHE_MEM_SYNC1_SPEC, 19, u32> {
        <crate::FieldWriter<'_, PRO_ICACHE_MEM_SYNC1_SPEC, 19, u32>>::new(self, 0)
    }
}
#[doc = "`PRO_ICACHE_MEM_SYNC1` register"]
pub struct PRO_ICACHE_MEM_SYNC1_SPEC;
unsafe impl crate::RegisterSpec for PRO_ICACHE_MEM_SYNC1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
