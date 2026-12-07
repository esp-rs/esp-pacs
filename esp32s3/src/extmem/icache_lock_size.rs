#[doc = "Register `ICACHE_LOCK_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ICACHE_LOCK_SIZE` writer"]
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
    #[doc = "Bits 0:15 - The bits are used to configure the length for lock operations. The bits are the counts of cache block. It should be combined with ICACHE_LOCK_ADDR_REG."]
    #[inline(always)]
    pub fn icache_lock_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - The bits are used to configure the length for lock operations. The bits are the counts of cache block. It should be combined with ICACHE_LOCK_ADDR_REG."]
    #[inline(always)]
    pub fn icache_lock_size(&mut self) -> crate::FieldWriter<'_, ICACHE_LOCK_SIZE_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ICACHE_LOCK_SIZE_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`ICACHE_LOCK_SIZE` register"]
pub struct ICACHE_LOCK_SIZE_SPEC;
unsafe impl crate::RegisterSpec for ICACHE_LOCK_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
