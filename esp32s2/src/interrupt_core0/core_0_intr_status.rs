#[doc = "Register `CORE_0_INTR_STATUS%s` reader"]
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
    #[doc = "Bits 0:31 - This register stores the status of the first 32 input interrupt sources."]
    #[inline(always)]
    pub fn pro_intr_status_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CORE_0_INTR_STATUS%s` register"]
pub struct CORE_0_INTR_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_INTR_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
