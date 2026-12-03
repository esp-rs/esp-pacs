#[doc = "Register `ENABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ENABLE` writer"]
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
    #[doc = "Bits 14:31 - GPIO0~17 output enable"]
    #[inline(always)]
    pub fn enable(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 14) & 0x0003_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 14:31 - GPIO0~17 output enable"]
    #[inline(always)]
    pub fn enable(&mut self) -> crate::FieldWriter<'_, ENABLE_SPEC, 18, u32> {
        <crate::FieldWriter<'_, ENABLE_SPEC, 18, u32>>::new(self, 14)
    }
}
#[doc = "`ENABLE` register"]
pub struct ENABLE_SPEC;
unsafe impl crate::RegisterSpec for ENABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
