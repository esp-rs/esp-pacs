#[doc = "Register `REC_TEC` reader"]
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
    #[doc = "Bits 0:8 - Represents the receiver error counter value."]
    #[inline(always)]
    pub fn rec_val(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 16:24 - Represents the transmitter error counter value."]
    #[inline(always)]
    pub fn tec_val(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x01ff) as u16)
    }
}
#[doc = "`REC_TEC` register"]
pub struct REC_TEC_SPEC;
unsafe impl crate::RegisterSpec for REC_TEC_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
