#[doc = "Register `GMAC_CTRL2` reader"]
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
    #[doc = "Bits 0:31 - N/A"]
    #[inline(always)]
    pub fn ptp_timestamp_h(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`GMAC_CTRL2` register"]
pub struct GMAC_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for GMAC_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
