#[doc = "Register `L1_ICACHE2_ACS_FAIL_ADDR` reader"]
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
    #[doc = "Bits 0:31 - The register records the address of fail-access when cache2 accesses L1-ICache."]
    #[inline(always)]
    pub fn l1_icache2_fail_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`L1_ICACHE2_ACS_FAIL_ADDR` register"]
pub struct L1_ICACHE2_ACS_FAIL_ADDR_SPEC;
unsafe impl crate::RegisterSpec for L1_ICACHE2_ACS_FAIL_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
