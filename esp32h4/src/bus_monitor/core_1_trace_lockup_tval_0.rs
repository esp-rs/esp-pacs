#[doc = "Register `CORE_1_TRACE_LOCKUP_TVAL_0` reader"]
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
    #[doc = "Bits 0:31 - Represents the latest lockup tval"]
    #[inline(always)]
    pub fn core_1_trace_lockup_recording_tval_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CORE_1_TRACE_LOCKUP_TVAL_0` register"]
pub struct CORE_1_TRACE_LOCKUP_TVAL_0_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_TRACE_LOCKUP_TVAL_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
