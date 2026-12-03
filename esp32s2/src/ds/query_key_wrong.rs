#[doc = "Register `QUERY_KEY_WRONG` reader"]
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
    #[doc = "Bits 0:3 - 1-15: HMAC was activated, but the DS peripheral did not successfully receive the DS_KEY value from the HMAC peripheral. The biggest value is 15. 0: HMAC is not activated."]
    #[inline(always)]
    pub fn query_key_wrong(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
#[doc = "`QUERY_KEY_WRONG` register"]
pub struct QUERY_KEY_WRONG_SPEC;
unsafe impl crate::RegisterSpec for QUERY_KEY_WRONG_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
