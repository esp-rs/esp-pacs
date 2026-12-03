#[doc = "Register `STATIC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `STATIC` writer"]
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
    #[doc = "Bit 1 - digital signature padding check bypass bit. \\\\ 1'b0: padding check enabled.\\\\ 1'b1: padding check skipped. \\\\"]
    #[inline(always)]
    pub fn skip_padding_check(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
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
    pub fn key_source(&mut self) -> crate::BitWriter<'_, STATIC_SPEC> {
        <crate::BitWriter<'_, STATIC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - digital signature padding check bypass bit. \\\\ 1'b0: padding check enabled.\\\\ 1'b1: padding check skipped. \\\\"]
    #[inline(always)]
    pub fn skip_padding_check(&mut self) -> crate::BitWriter<'_, STATIC_SPEC> {
        <crate::BitWriter<'_, STATIC_SPEC>>::new(self, 1)
    }
}
#[doc = "`STATIC` register"]
pub struct STATIC_SPEC;
unsafe impl crate::RegisterSpec for STATIC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
