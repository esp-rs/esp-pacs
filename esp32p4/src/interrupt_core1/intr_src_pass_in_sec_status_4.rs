#[doc = "Register `INTR_SRC_PASS_IN_SEC_STATUS_4` reader"]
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
    #[doc = "Bits 0:31 - NA"]
    #[inline(always)]
    pub fn core1_intr_src_pass_in_sec_status_4(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`INTR_SRC_PASS_IN_SEC_STATUS_4` register"]
pub struct INTR_SRC_PASS_IN_SEC_STATUS_4_SPEC;
unsafe impl crate::RegisterSpec for INTR_SRC_PASS_IN_SEC_STATUS_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
