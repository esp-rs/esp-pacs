#[doc = "Register `QUERY_ERROR` reader"]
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
    #[doc = "Bit 0 - Represents whether or not an HMAC key matches the purpose. \\\\0: Match \\\\1: Error"]
    #[inline(always)]
    pub fn query_check(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`QUERY_ERROR` register"]
pub struct QUERY_ERROR_SPEC;
unsafe impl crate::RegisterSpec for QUERY_ERROR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
