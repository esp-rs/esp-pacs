#[doc = "Register `CPU_PERI1_TIMEOUT_UID` reader"]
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
    #[doc = "Bits 0:7 - Represents the master id\\[5:0\\] and master permission\\[6:5\\] when trigger timeout. This register will be cleared after the interrupt is cleared."]
    #[inline(always)]
    pub fn cpu_peri1_timeout_uid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
#[doc = "`CPU_PERI1_TIMEOUT_UID` register"]
pub struct CPU_PERI1_TIMEOUT_UID_SPEC;
unsafe impl crate::RegisterSpec for CPU_PERI1_TIMEOUT_UID_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
