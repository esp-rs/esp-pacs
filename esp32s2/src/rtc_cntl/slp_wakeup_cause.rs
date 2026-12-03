#[doc = "Register `SLP_WAKEUP_CAUSE` reader"]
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
    #[doc = "Bits 0:16 - Stores the wakeup cause."]
    #[inline(always)]
    pub fn wakeup_cause(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0001_ffff)
    }
}
#[doc = "`SLP_WAKEUP_CAUSE` register"]
pub struct SLP_WAKEUP_CAUSE_SPEC;
unsafe impl crate::RegisterSpec for SLP_WAKEUP_CAUSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
