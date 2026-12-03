#[doc = "Register `SLICE_HEADER_BYTE1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLICE_HEADER_BYTE1` writer"]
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
    #[doc = "Bits 0:31 - Configures Slice Header high 32 bit"]
    #[inline(always)]
    pub fn slice_byte_msb(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Configures Slice Header high 32 bit"]
    #[inline(always)]
    pub fn slice_byte_msb(&mut self) -> crate::FieldWriter<'_, SLICE_HEADER_BYTE1_SPEC, 32, u32> {
        <crate::FieldWriter<'_, SLICE_HEADER_BYTE1_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`SLICE_HEADER_BYTE1` register"]
pub struct SLICE_HEADER_BYTE1_SPEC;
unsafe impl crate::RegisterSpec for SLICE_HEADER_BYTE1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
