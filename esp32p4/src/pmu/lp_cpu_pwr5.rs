#[doc = "Register `LP_CPU_PWR5` reader"]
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
    #[doc = "Bits 0:30 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_reject_cause(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
}
#[doc = "`LP_CPU_PWR5` register"]
pub struct LP_CPU_PWR5_SPEC;
unsafe impl crate::RegisterSpec for LP_CPU_PWR5_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
