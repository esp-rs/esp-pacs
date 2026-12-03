#[doc = "Register `HP2LP_INTR_GROUP3_ST` reader"]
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
    #[doc = "Bits 0:13 - Each bit indicates the status of corresponding peripheral interrupt to LP CPU."]
    #[inline(always)]
    pub fn h2lp_intr_group3_st(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
}
#[doc = "`HP2LP_INTR_GROUP3_ST` register"]
pub struct HP2LP_INTR_GROUP3_ST_SPEC;
unsafe impl crate::RegisterSpec for HP2LP_INTR_GROUP3_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
