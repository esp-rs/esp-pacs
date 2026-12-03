#[doc = "Register `ENDIAN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ENDIAN` writer"]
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
    #[doc = "Bits 0:5 - Defines the endianness of input and output texts. & \\[1:0\\] key endian # \\[3:2\\] text_in endian or in_stream endian # \\[5:4\\] text_out endian or out_stream endian # &"]
    #[inline(always)]
    pub fn endian(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Defines the endianness of input and output texts. & \\[1:0\\] key endian # \\[3:2\\] text_in endian or in_stream endian # \\[5:4\\] text_out endian or out_stream endian # &"]
    #[inline(always)]
    pub fn endian(&mut self) -> crate::FieldWriter<'_, ENDIAN_SPEC, 6> {
        <crate::FieldWriter<'_, ENDIAN_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`ENDIAN` register"]
pub struct ENDIAN_SPEC;
unsafe impl crate::RegisterSpec for ENDIAN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
