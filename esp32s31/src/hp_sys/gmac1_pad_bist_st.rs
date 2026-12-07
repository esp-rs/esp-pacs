#[doc = "Register `GMAC1_PAD_BIST_ST` reader"]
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
    #[doc = "Bits 0:5 - Indicate number of clock cycles received for pad bist debug"]
    #[inline(always)]
    pub fn gmac1_pad_bist_rcnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "`GMAC1_PAD_BIST_ST` register"]
pub struct GMAC1_PAD_BIST_ST_SPEC;
unsafe impl crate::RegisterSpec for GMAC1_PAD_BIST_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
