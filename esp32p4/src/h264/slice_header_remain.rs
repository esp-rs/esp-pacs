#[doc = "Register `SLICE_HEADER_REMAIN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLICE_HEADER_REMAIN` writer"]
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
    #[doc = "Bits 0:2 - Configures Slice Header remain bit number"]
    #[inline(always)]
    pub fn slice_remain_bitlength(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:10 - Configures Slice Header remain bit"]
    #[inline(always)]
    pub fn slice_remain_bit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures Slice Header remain bit number"]
    #[inline(always)]
    pub fn slice_remain_bitlength(
        &mut self,
    ) -> crate::FieldWriter<'_, SLICE_HEADER_REMAIN_SPEC, 3> {
        <crate::FieldWriter<'_, SLICE_HEADER_REMAIN_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:10 - Configures Slice Header remain bit"]
    #[inline(always)]
    pub fn slice_remain_bit(&mut self) -> crate::FieldWriter<'_, SLICE_HEADER_REMAIN_SPEC, 8> {
        <crate::FieldWriter<'_, SLICE_HEADER_REMAIN_SPEC, 8>>::new(self, 3)
    }
}
#[doc = "`SLICE_HEADER_REMAIN` register"]
pub struct SLICE_HEADER_REMAIN_SPEC;
unsafe impl crate::RegisterSpec for SLICE_HEADER_REMAIN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
