#[doc = "Register `CORE_0_TRACE_LOCKUP_CAUSE_1` reader"]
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
    #[doc = "Bits 0:5 - Represents the last lockup cause"]
    #[inline(always)]
    pub fn core_0_trace_lockup_recording_cause_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "`CORE_0_TRACE_LOCKUP_CAUSE_1` register"]
pub struct CORE_0_TRACE_LOCKUP_CAUSE_1_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_TRACE_LOCKUP_CAUSE_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
