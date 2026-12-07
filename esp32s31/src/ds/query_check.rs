#[doc = "Register `QUERY_CHECK` reader"]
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
    #[doc = "Bit 0 - Represents whether or not the MD check passes.\\\\ 0: The MD check passes\\\\ 1: The MD check fails\\\\"]
    #[inline(always)]
    pub fn md_error(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents whether or not the padding check passes.\\\\ 0: The padding check passes\\\\ 1: The padding check fails\\\\"]
    #[inline(always)]
    pub fn padding_bad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`QUERY_CHECK` register"]
pub struct QUERY_CHECK_SPEC;
unsafe impl crate::RegisterSpec for QUERY_CHECK_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
