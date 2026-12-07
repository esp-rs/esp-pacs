#[doc = "Register `OUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT` writer"]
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
    #[doc = "Bits 14:31 - GPIO0~17 output value"]
    #[inline(always)]
    pub fn data(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 14:31 - GPIO0~17 output value"]
    #[inline(always)]
    pub fn data(&mut self) -> crate::FieldWriter<'_, OUT_SPEC, 18, u32> {
        <crate::FieldWriter<'_, OUT_SPEC, 18, u32>>::new(self, 14)
    }
}
#[doc = "`OUT` register"]
pub struct OUT_SPEC;
unsafe impl crate::RegisterSpec for OUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
