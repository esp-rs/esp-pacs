#[doc = "Register `GET_LINE_CODE_W1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GET_LINE_CODE_W1` writer"]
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
    #[doc = "Bits 0:7 - The value of bCharFormat set by software which is requested by GET_LINE_CODING command."]
    #[inline(always)]
    pub fn get_bdata_bits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - The value of bParityTpye set by software which is requested by GET_LINE_CODING command."]
    #[inline(always)]
    pub fn get_bparity_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - The value of bDataBits set by software which is requested by GET_LINE_CODING command."]
    #[inline(always)]
    pub fn get_bchar_format(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - The value of bCharFormat set by software which is requested by GET_LINE_CODING command."]
    #[inline(always)]
    pub fn get_bdata_bits(&mut self) -> crate::FieldWriter<'_, GET_LINE_CODE_W1_SPEC, 8> {
        <crate::FieldWriter<'_, GET_LINE_CODE_W1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - The value of bParityTpye set by software which is requested by GET_LINE_CODING command."]
    #[inline(always)]
    pub fn get_bparity_type(&mut self) -> crate::FieldWriter<'_, GET_LINE_CODE_W1_SPEC, 8> {
        <crate::FieldWriter<'_, GET_LINE_CODE_W1_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - The value of bDataBits set by software which is requested by GET_LINE_CODING command."]
    #[inline(always)]
    pub fn get_bchar_format(&mut self) -> crate::FieldWriter<'_, GET_LINE_CODE_W1_SPEC, 8> {
        <crate::FieldWriter<'_, GET_LINE_CODE_W1_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`GET_LINE_CODE_W1` register"]
pub struct GET_LINE_CODE_W1_SPEC;
unsafe impl crate::RegisterSpec for GET_LINE_CODE_W1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
