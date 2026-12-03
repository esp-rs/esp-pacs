#[doc = "Register `CPU_PERI1_TIMEOUT_ADDR` reader"]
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
    #[doc = "Bits 0:31 - Represents the address information of abnormal access."]
    #[inline(always)]
    pub fn cpu_peri1_timeout_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CPU_PERI1_TIMEOUT_ADDR` register"]
pub struct CPU_PERI1_TIMEOUT_ADDR_SPEC;
unsafe impl crate::RegisterSpec for CPU_PERI1_TIMEOUT_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
