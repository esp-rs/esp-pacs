#[doc = "Register `TRACE_LOCKUP_CAUSE_1` reader"]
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
    #[doc = "Bits 0:11 - Represents the last lockup cause"]
    #[inline(always)]
    pub fn trace_lockup_recording_cause_1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
#[doc = "`TRACE_LOCKUP_CAUSE_1` register"]
pub struct TRACE_LOCKUP_CAUSE_1_SPEC;
unsafe impl crate::RegisterSpec for TRACE_LOCKUP_CAUSE_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
