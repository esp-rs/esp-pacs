#[doc = "Register `KEY_SOURCE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `KEY_SOURCE` writer"]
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
    #[doc = "Bit 0 - digital signature key source bit. \\\\ 1'b0: key is from hmac.\\\\ 1'b1: key is from key manager. \\\\"]
    #[inline(always)]
    pub fn key_source(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - digital signature key source bit. \\\\ 1'b0: key is from hmac.\\\\ 1'b1: key is from key manager. \\\\"]
    #[inline(always)]
    pub fn key_source(&mut self) -> crate::BitWriter<'_, KEY_SOURCE_SPEC> {
        <crate::BitWriter<'_, KEY_SOURCE_SPEC>>::new(self, 0)
    }
}
#[doc = "`KEY_SOURCE` register"]
pub struct KEY_SOURCE_SPEC;
unsafe impl crate::RegisterSpec for KEY_SOURCE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
