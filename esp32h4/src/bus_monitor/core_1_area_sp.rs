#[doc = "Register `CORE_1_AREA_SP` reader"]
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
    #[doc = "Bits 0:31 - Represents the SP value when an interrupt is triggered during region monitoring."]
    #[inline(always)]
    pub fn core_1_area_sp(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CORE_1_AREA_SP` register"]
pub struct CORE_1_AREA_SP_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_AREA_SP_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
