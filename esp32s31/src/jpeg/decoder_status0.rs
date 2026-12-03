#[doc = "Register `DECODER_STATUS0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:25 - Reserved"]
    #[inline(always)]
    pub fn decode_byte_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
    #[doc = "Bits 26:29 - Reserved"]
    #[inline(always)]
    pub fn header_dec_st(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x0f) as u8)
    }
    #[doc = "Bits 30:31 - Reserved"]
    #[inline(always)]
    pub fn decode_sample_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
#[doc = "`DECODER_STATUS0` register"]
pub struct DECODER_STATUS0_SPEC;
unsafe impl crate::RegisterSpec for DECODER_STATUS0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
