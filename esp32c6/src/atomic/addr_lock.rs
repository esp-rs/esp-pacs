#[doc = "Register `ADDR_LOCK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADDR_LOCK` writer"]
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
    #[doc = "Bits 0:1 - read to acquire hardware lock, write to release hardware lock"]
    #[inline(always)]
    pub fn lock(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - read to acquire hardware lock, write to release hardware lock"]
    #[inline(always)]
    pub fn lock(&mut self) -> crate::FieldWriter<'_, ADDR_LOCK_SPEC, 2> {
        <crate::FieldWriter<'_, ADDR_LOCK_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`ADDR_LOCK` register"]
pub struct ADDR_LOCK_SPEC;
unsafe impl crate::RegisterSpec for ADDR_LOCK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
