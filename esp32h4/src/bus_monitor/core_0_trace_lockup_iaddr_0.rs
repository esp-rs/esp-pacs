#[doc = "Register `CORE_0_TRACE_LOCKUP_IADDR_0` reader"]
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
    #[doc = "Bits 0:31 - Represents the latest lockup iaddr"]
    #[inline(always)]
    pub fn core_0_trace_lockup_recording_iaddr_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CORE_0_TRACE_LOCKUP_IADDR_0` register"]
pub struct CORE_0_TRACE_LOCKUP_IADDR_0_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_TRACE_LOCKUP_IADDR_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
