#[doc = "Register `L1_IBUS3_ACS_CONFLICT_CNT` reader"]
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
    #[doc = "Bits 0:31 - The register records the number of access-conflicts when bus3 accesses L1-ICache3."]
    #[inline(always)]
    pub fn l1_ibus3_conflict_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`L1_IBUS3_ACS_CONFLICT_CNT` register"]
pub struct L1_IBUS3_ACS_CONFLICT_CNT_SPEC;
unsafe impl crate::RegisterSpec for L1_IBUS3_ACS_CONFLICT_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
