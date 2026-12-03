#[doc = "Register `LOCK_ADDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOCK_ADDR` writer"]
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
    #[doc = "Bits 0:31 - Configures the starting virtual address for the locking or unlocking operation. This field should be configured together with CACHE_LOCK_SIZE_REG."]
    #[inline(always)]
    pub fn lock_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Configures the starting virtual address for the locking or unlocking operation. This field should be configured together with CACHE_LOCK_SIZE_REG."]
    #[inline(always)]
    pub fn lock_addr(&mut self) -> crate::FieldWriter<'_, LOCK_ADDR_SPEC, 32, u32> {
        <crate::FieldWriter<'_, LOCK_ADDR_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`LOCK_ADDR` register"]
pub struct LOCK_ADDR_SPEC;
unsafe impl crate::RegisterSpec for LOCK_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
