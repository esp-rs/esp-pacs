#[doc = "Register `ICACHE_PRELOCK_SCT_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ICACHE_PRELOCK_SCT_SIZE` writer"]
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
    #[doc = "Bits 0:15 - The bits are used to configure the second length of data locking, which is combined with ICACHE_PRELOCK_SCT1_ADDR_REG"]
    #[inline(always)]
    pub fn icache_prelock_sct1_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - The bits are used to configure the first length of data locking, which is combined with ICACHE_PRELOCK_SCT0_ADDR_REG"]
    #[inline(always)]
    pub fn icache_prelock_sct0_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - The bits are used to configure the second length of data locking, which is combined with ICACHE_PRELOCK_SCT1_ADDR_REG"]
    #[inline(always)]
    pub fn icache_prelock_sct1_size(
        &mut self,
    ) -> crate::FieldWriter<'_, ICACHE_PRELOCK_SCT_SIZE_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ICACHE_PRELOCK_SCT_SIZE_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - The bits are used to configure the first length of data locking, which is combined with ICACHE_PRELOCK_SCT0_ADDR_REG"]
    #[inline(always)]
    pub fn icache_prelock_sct0_size(
        &mut self,
    ) -> crate::FieldWriter<'_, ICACHE_PRELOCK_SCT_SIZE_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ICACHE_PRELOCK_SCT_SIZE_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`ICACHE_PRELOCK_SCT_SIZE` register"]
pub struct ICACHE_PRELOCK_SCT_SIZE_SPEC;
unsafe impl crate::RegisterSpec for ICACHE_PRELOCK_SCT_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
