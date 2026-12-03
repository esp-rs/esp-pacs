#[doc = "Register `CPU_PWAIT_MODE` reader"]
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
    #[doc = "Bits 0:1 - Indicate status of core0 and core1 pwait"]
    #[inline(always)]
    pub fn cpu_pwait_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
#[doc = "`CPU_PWAIT_MODE` register"]
pub struct CPU_PWAIT_MODE_SPEC;
unsafe impl crate::RegisterSpec for CPU_PWAIT_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
