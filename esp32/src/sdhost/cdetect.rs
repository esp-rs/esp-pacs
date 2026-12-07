#[doc = "Register `CDETECT` reader"]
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
    #[doc = "Bits 0:1 - Value on sdhost_card_detect_n input ports (1 bit per card), read-only bits. 0 represents presence of card. Only NUM_CARDS number of bits are implemented."]
    #[inline(always)]
    pub fn card_detect_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
#[doc = "`CDETECT` register"]
pub struct CDETECT_SPEC;
unsafe impl crate::RegisterSpec for CDETECT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
