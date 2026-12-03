#[doc = "Register `PRO_ICACHE_LOCK1_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_ICACHE_LOCK1_SIZE` writer"]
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
    #[doc = "Bits 0:15 - The bits are used to configure the second length of data locking, which is combined with PRO_ICACHE_LOCK1_ADDR_REG"]
    #[inline(always)]
    pub fn pro_icache_lock1_size(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - The bits are used to configure the second length of data locking, which is combined with PRO_ICACHE_LOCK1_ADDR_REG"]
    #[inline(always)]
    pub fn pro_icache_lock1_size(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_ICACHE_LOCK1_SIZE_SPEC, 16, u16> {
        <crate::FieldWriter<'_, PRO_ICACHE_LOCK1_SIZE_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`PRO_ICACHE_LOCK1_SIZE` register"]
pub struct PRO_ICACHE_LOCK1_SIZE_SPEC;
unsafe impl crate::RegisterSpec for PRO_ICACHE_LOCK1_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
