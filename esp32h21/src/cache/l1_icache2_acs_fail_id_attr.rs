#[doc = "Register `L1_ICACHE2_ACS_FAIL_ID_ATTR` reader"]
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
    #[doc = "Bits 0:15 - The register records the ID of fail-access when cache2 accesses L1-ICache."]
    #[inline(always)]
    pub fn l1_icache2_fail_id(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - The register records the attribution of fail-access when cache2 accesses L1-ICache."]
    #[inline(always)]
    pub fn l1_icache2_fail_attr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`L1_ICACHE2_ACS_FAIL_ID_ATTR` register"]
pub struct L1_ICACHE2_ACS_FAIL_ID_ATTR_SPEC;
unsafe impl crate::RegisterSpec for L1_ICACHE2_ACS_FAIL_ID_ATTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
