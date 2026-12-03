#[doc = "Register `DECODER_STATUS1` reader"]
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
    #[doc = "Bits 0:15 - Reserved"]
    #[inline(always)]
    pub fn encode_data(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:22 - Reserved"]
    #[inline(always)]
    pub fn count_q(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x7f) as u8)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn mcu_fsm_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:31 - Reserved"]
    #[inline(always)]
    pub fn decode_data(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`DECODER_STATUS1` register"]
pub struct DECODER_STATUS1_SPEC;
unsafe impl crate::RegisterSpec for DECODER_STATUS1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
