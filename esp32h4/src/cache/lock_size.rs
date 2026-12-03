#[doc = "Register `LOCK_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOCK_SIZE` writer"]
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
    #[doc = "Bits 0:15 - Those bits are used to configure the size of the lock/unlock operation, which should be used together with CACHE_LOCK_ADDR_REG"]
    #[inline(always)]
    pub fn lock_size(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - Those bits are used to configure the size of the lock/unlock operation, which should be used together with CACHE_LOCK_ADDR_REG"]
    #[inline(always)]
    pub fn lock_size(&mut self) -> crate::FieldWriter<'_, LOCK_SIZE_SPEC, 16, u16> {
        <crate::FieldWriter<'_, LOCK_SIZE_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`LOCK_SIZE` register"]
pub struct LOCK_SIZE_SPEC;
unsafe impl crate::RegisterSpec for LOCK_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
