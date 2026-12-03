#[doc = "Register `CORE_1_SRC_PASS_IN_SEC_STATUS%s` reader"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn int_src_pass_in_sec_status(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CORE_1_SRC_PASS_IN_SEC_STATUS%s` register"]
pub struct CORE_1_SRC_PASS_IN_SEC_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_SRC_PASS_IN_SEC_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
