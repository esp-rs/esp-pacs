#[doc = "Register `TEXT_OUT[%s]` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TEXT_OUT[%s]` writer"]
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
    #[doc = "Bits 0:31 - Stores the result data when the AES accelerator operates in the Typical AES working mode."]
    #[inline(always)]
    pub fn text_out(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Stores the result data when the AES accelerator operates in the Typical AES working mode."]
    #[inline(always)]
    pub fn text_out(&mut self) -> crate::FieldWriter<'_, TEXT_OUT_SPEC, 32, u32> {
        <crate::FieldWriter<'_, TEXT_OUT_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`TEXT_OUT[%s]` register"]
pub struct TEXT_OUT_SPEC;
unsafe impl crate::RegisterSpec for TEXT_OUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
