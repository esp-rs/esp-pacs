#[doc = "Register `_3_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `_3_MODE` writer"]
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
    #[doc = "Bits 0:2 - Sha3 mode"]
    #[inline(always)]
    pub fn _3_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Sha3 mode"]
    #[inline(always)]
    pub fn _3_mode(&mut self) -> crate::FieldWriter<'_, _3_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, _3_MODE_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`_3_MODE` register"]
pub struct _3_MODE_SPEC;
unsafe impl crate::RegisterSpec for _3_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
