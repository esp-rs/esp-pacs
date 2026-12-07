#[doc = "Register `QUERY_BUSY` reader"]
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
    #[doc = "Bit 0 - Represents whether or not the DS module is idle.\\\\ 0: The DS module is idle\\\\ 1: The DS module is busy\\\\"]
    #[inline(always)]
    pub fn query_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`QUERY_BUSY` register"]
pub struct QUERY_BUSY_SPEC;
unsafe impl crate::RegisterSpec for QUERY_BUSY_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
