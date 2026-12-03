#[doc = "Register `TRACE_LOCKUP_CAUSE_0` reader"]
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
    #[doc = "Bits 0:11 - Represents the latest lockup cause"]
    #[inline(always)]
    pub fn trace_lockup_recording_cause_0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
#[doc = "`TRACE_LOCKUP_CAUSE_0` register"]
pub struct TRACE_LOCKUP_CAUSE_0_SPEC;
unsafe impl crate::RegisterSpec for TRACE_LOCKUP_CAUSE_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
