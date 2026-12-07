#[doc = "Register `PRO_CPU_RECORD_PID` reader"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn record_pro_pid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
#[doc = "`PRO_CPU_RECORD_PID` register"]
pub struct PRO_CPU_RECORD_PID_SPEC;
unsafe impl crate::RegisterSpec for PRO_CPU_RECORD_PID_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
