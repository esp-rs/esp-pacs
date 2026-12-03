#[doc = "Register `APP_CACHE_LOCK_ADDR%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APP_CACHE_LOCK_ADDR%s` writer"]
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
    #[doc = "Bits 0:13"]
    #[inline(always)]
    pub fn pre(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 14:17"]
    #[inline(always)]
    pub fn min(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x0f) as u8)
    }
    #[doc = "Bits 18:21"]
    #[inline(always)]
    pub fn max(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13"]
    #[inline(always)]
    pub fn pre(&mut self) -> crate::FieldWriter<'_, APP_CACHE_LOCK_ADDR_SPEC, 14, u16> {
        <crate::FieldWriter<'_, APP_CACHE_LOCK_ADDR_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bits 14:17"]
    #[inline(always)]
    pub fn min(&mut self) -> crate::FieldWriter<'_, APP_CACHE_LOCK_ADDR_SPEC, 4> {
        <crate::FieldWriter<'_, APP_CACHE_LOCK_ADDR_SPEC, 4>>::new(self, 14)
    }
    #[doc = "Bits 18:21"]
    #[inline(always)]
    pub fn max(&mut self) -> crate::FieldWriter<'_, APP_CACHE_LOCK_ADDR_SPEC, 4> {
        <crate::FieldWriter<'_, APP_CACHE_LOCK_ADDR_SPEC, 4>>::new(self, 18)
    }
}
#[doc = "`APP_CACHE_LOCK_ADDR%s` register"]
pub struct APP_CACHE_LOCK_ADDR_SPEC;
unsafe impl crate::RegisterSpec for APP_CACHE_LOCK_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
