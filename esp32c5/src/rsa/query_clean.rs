#[doc = "Register `QUERY_CLEAN` reader"]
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
    #[doc = "Bit 0 - Represents whether or not the RSA memory completes initialization.\\\\ 0: Not complete\\\\ 1: Completed\\\\"]
    #[inline(always)]
    pub fn query_clean(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`QUERY_CLEAN` register"]
pub struct QUERY_CLEAN_SPEC;
unsafe impl crate::RegisterSpec for QUERY_CLEAN_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
