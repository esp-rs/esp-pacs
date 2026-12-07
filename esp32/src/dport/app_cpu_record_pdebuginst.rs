#[doc = "Register `APP_CPU_RECORD_PDEBUGINST` reader"]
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
    pub fn record_app_pdebuginst(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`APP_CPU_RECORD_PDEBUGINST` register"]
pub struct APP_CPU_RECORD_PDEBUGINST_SPEC;
unsafe impl crate::RegisterSpec for APP_CPU_RECORD_PDEBUGINST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
