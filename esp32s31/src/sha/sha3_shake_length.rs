#[doc = "Register `SHA3_SHAKE_LENGTH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SHA3_SHAKE_LENGTH` writer"]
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
    #[doc = "Bits 0:20 - SHAKE output hash word length"]
    #[inline(always)]
    pub fn shake_length(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x001f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:20 - SHAKE output hash word length"]
    #[inline(always)]
    pub fn shake_length(&mut self) -> crate::FieldWriter<'_, SHA3_SHAKE_LENGTH_SPEC, 21, u32> {
        <crate::FieldWriter<'_, SHA3_SHAKE_LENGTH_SPEC, 21, u32>>::new(self, 0)
    }
}
#[doc = "`SHA3_SHAKE_LENGTH` register"]
pub struct SHA3_SHAKE_LENGTH_SPEC;
unsafe impl crate::RegisterSpec for SHA3_SHAKE_LENGTH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x32;
}
