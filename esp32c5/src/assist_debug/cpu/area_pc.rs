#[doc = "Register `AREA_PC` reader"]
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
    #[doc = "Bits 0:31 - Represents the PC value when an interrupt is triggered during region monitoring."]
    #[inline(always)]
    pub fn area_pc(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`AREA_PC` register"]
pub struct AREA_PC_SPEC;
unsafe impl crate::RegisterSpec for AREA_PC_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
