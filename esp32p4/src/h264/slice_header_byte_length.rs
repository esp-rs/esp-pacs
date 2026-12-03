#[doc = "Register `SLICE_HEADER_BYTE_LENGTH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLICE_HEADER_BYTE_LENGTH` writer"]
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
    #[doc = "Bits 0:3 - Configures Slice Header byte number"]
    #[inline(always)]
    pub fn slice_byte_length(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:3 - Configures Slice Header byte number"]
    #[inline(always)]
    pub fn slice_byte_length(
        &mut self,
    ) -> crate::FieldWriter<'_, SLICE_HEADER_BYTE_LENGTH_SPEC, 4> {
        <crate::FieldWriter<'_, SLICE_HEADER_BYTE_LENGTH_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`SLICE_HEADER_BYTE_LENGTH` register"]
pub struct SLICE_HEADER_BYTE_LENGTH_SPEC;
unsafe impl crate::RegisterSpec for SLICE_HEADER_BYTE_LENGTH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
