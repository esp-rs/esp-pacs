#[doc = "Register `BUS_TIMEOUT_UID` reader"]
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
    #[doc = "Bits 0:6 - when bus timeout, this register will record the timeout master device"]
    #[inline(always)]
    pub fn lp_peri_timeout_uid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "`BUS_TIMEOUT_UID` register"]
pub struct BUS_TIMEOUT_UID_SPEC;
unsafe impl crate::RegisterSpec for BUS_TIMEOUT_UID_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
