#[doc = "Register `CACHE_ACS_FAIL_INT_ST` reader"]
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
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn icache2_fail_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit indicates the interrupt status of access fail that occurs in DCache due to cpu accesses DCache."]
    #[inline(always)]
    pub fn cache_fail_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
#[doc = "`CACHE_ACS_FAIL_INT_ST` register"]
pub struct CACHE_ACS_FAIL_INT_ST_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ACS_FAIL_INT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
