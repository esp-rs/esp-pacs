#[doc = "Register `QUERY_IDLE` reader"]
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
    #[doc = "Bit 0 - query rsa idle. 1'b0: busy, 1'b1: idle"]
    #[inline(always)]
    pub fn query_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`QUERY_IDLE` register"]
pub struct QUERY_IDLE_SPEC;
unsafe impl crate::RegisterSpec for QUERY_IDLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
