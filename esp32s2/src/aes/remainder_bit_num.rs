#[doc = "Register `REMAINDER_BIT_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REMAINDER_BIT_NUM` writer"]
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
    #[doc = "Bits 0:6 - Stores the Remainder Bit Number for the GCM operation."]
    #[inline(always)]
    pub fn remainder_bit_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Stores the Remainder Bit Number for the GCM operation."]
    #[inline(always)]
    pub fn remainder_bit_num(&mut self) -> crate::FieldWriter<'_, REMAINDER_BIT_NUM_SPEC, 7> {
        <crate::FieldWriter<'_, REMAINDER_BIT_NUM_SPEC, 7>>::new(self, 0)
    }
}
#[doc = "`REMAINDER_BIT_NUM` register"]
pub struct REMAINDER_BIT_NUM_SPEC;
unsafe impl crate::RegisterSpec for REMAINDER_BIT_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
