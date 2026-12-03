#[doc = "Register `ICM_DLOCK_TIMEOUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ICM_DLOCK_TIMEOUT` writer"]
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
    #[doc = "Bits 0:12"]
    #[inline(always)]
    pub fn dlock_timeout(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:12"]
    #[inline(always)]
    pub fn dlock_timeout(&mut self) -> crate::FieldWriter<'_, ICM_DLOCK_TIMEOUT_SPEC, 13, u16> {
        <crate::FieldWriter<'_, ICM_DLOCK_TIMEOUT_SPEC, 13, u16>>::new(self, 0)
    }
}
#[doc = "`ICM_DLOCK_TIMEOUT` register"]
pub struct ICM_DLOCK_TIMEOUT_SPEC;
unsafe impl crate::RegisterSpec for ICM_DLOCK_TIMEOUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
