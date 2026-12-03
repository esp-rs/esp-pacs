#[doc = "Register `SAR1_STATUS` reader"]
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
    #[doc = "Bits 29:31"]
    #[inline(always)]
    pub fn sar1_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
#[doc = "`SAR1_STATUS` register"]
pub struct SAR1_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SAR1_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
