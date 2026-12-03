#[doc = "Register `MTIMELOAD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u64,
}
#[doc = "Register `MTIMELOAD` writer"]
#[repr(transparent)]
pub struct W {
    bits: u64,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u64 {
        self.bits
    }
    #[doc = "Bits 0:63 - Represents the value to be loaded to the system counter."]
    #[inline(always)]
    pub fn mtimeload(&self) -> crate::FieldReader<u64> {
        <crate::FieldReader<u64>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u64) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:63 - Represents the value to be loaded to the system counter."]
    #[inline(always)]
    pub fn mtimeload(&mut self) -> crate::FieldWriter<'_, MTIMELOAD_SPEC, 64, u64> {
        <crate::FieldWriter<'_, MTIMELOAD_SPEC, 64, u64>>::new(self, 0)
    }
}
#[doc = "`MTIMELOAD` register"]
pub struct MTIMELOAD_SPEC;
unsafe impl crate::RegisterSpec for MTIMELOAD_SPEC {
    type Ux = u64;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
