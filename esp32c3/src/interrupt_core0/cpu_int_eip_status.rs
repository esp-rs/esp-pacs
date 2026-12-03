#[doc = "Register `CPU_INT_EIP_STATUS` reader"]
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
    #[doc = "Bits 0:31 - reg_core0_cpu_int_eip_status"]
    #[inline(always)]
    pub fn cpu_int_eip_status(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CPU_INT_EIP_STATUS` register"]
pub struct CPU_INT_EIP_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CPU_INT_EIP_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
