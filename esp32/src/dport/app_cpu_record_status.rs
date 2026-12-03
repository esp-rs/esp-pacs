#[doc = "Register `APP_CPU_RECORD_STATUS` reader"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn app_cpu_recording(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`APP_CPU_RECORD_STATUS` register"]
pub struct APP_CPU_RECORD_STATUS_SPEC;
unsafe impl crate::RegisterSpec for APP_CPU_RECORD_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
