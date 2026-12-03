#[doc = "Register `L1_CACHE_ACS_FAIL_ID_ATTR` reader"]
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
    #[doc = "Bits 0:15 - Represents the ID of the failed access to the L1 cache.\\\\ Bit 4: BUS0\\\\ Bit 5: BUS1\\\\ Others: reserved\\\\"]
    #[inline(always)]
    pub fn l1_cache_fail_id(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Represents the attribute of the failed access to the L1 cache.\\\\ Bit 0: Fetching instructions\\\\ Bit 1: Reading data\\\\ Bit 7: non-cacheable\\\\ Others: reserved\\\\"]
    #[inline(always)]
    pub fn l1_cache_fail_attr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`L1_CACHE_ACS_FAIL_ID_ATTR` register"]
pub struct L1_CACHE_ACS_FAIL_ID_ATTR_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_ACS_FAIL_ID_ATTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
