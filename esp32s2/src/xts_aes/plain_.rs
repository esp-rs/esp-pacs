#[doc = "Register `PLAIN_%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PLAIN_%s` writer"]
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
    #[doc = "Bits 0:31 - This register stores %sth 32-bit piece of plaintext."]
    #[inline(always)]
    pub fn plain(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - This register stores %sth 32-bit piece of plaintext."]
    #[inline(always)]
    pub fn plain(&mut self) -> crate::FieldWriter<'_, PLAIN__SPEC, 32, u32> {
        <crate::FieldWriter<'_, PLAIN__SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`PLAIN_%s` register"]
pub struct PLAIN__SPEC;
unsafe impl crate::RegisterSpec for PLAIN__SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
