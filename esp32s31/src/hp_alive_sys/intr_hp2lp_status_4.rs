#[doc = "Register `INTR_HP2LP_STATUS_4` reader"]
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
    #[doc = "Bits 0:7 - reserved"]
    #[inline(always)]
    pub fn intr_hp2lp_status_4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
#[doc = "`INTR_HP2LP_STATUS_4` register"]
pub struct INTR_HP2LP_STATUS_4_SPEC;
unsafe impl crate::RegisterSpec for INTR_HP2LP_STATUS_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
