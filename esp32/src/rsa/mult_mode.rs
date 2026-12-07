#[doc = "Register `MULT_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MULT_MODE` writer"]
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
    #[doc = "Bits 0:3 - This register contains the mode of modular multiplication and multiplication."]
    #[inline(always)]
    pub fn mult_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - This register contains the mode of modular multiplication and multiplication."]
    #[inline(always)]
    pub fn mult_mode(&mut self) -> crate::FieldWriter<'_, MULT_MODE_SPEC, 4> {
        <crate::FieldWriter<'_, MULT_MODE_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`MULT_MODE` register"]
pub struct MULT_MODE_SPEC;
unsafe impl crate::RegisterSpec for MULT_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
