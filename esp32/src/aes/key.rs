#[doc = "Register `KEY[%s]` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `KEY[%s]` writer"]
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
    #[doc = "Bits 0:7 - AES key material register."]
    #[inline(always)]
    pub fn key(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - AES key material register."]
    #[inline(always)]
    pub fn key(&mut self) -> crate::FieldWriter<'_, KEY_SPEC, 8> {
        <crate::FieldWriter<'_, KEY_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`KEY[%s]` register"]
pub struct KEY_SPEC;
unsafe impl crate::RegisterSpec for KEY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
