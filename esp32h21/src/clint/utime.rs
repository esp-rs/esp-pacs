#[doc = "Register `UTIME` reader"]
#[repr(transparent)]
pub struct R {
    bits: u64,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u64 {
        self.bits
    }
    #[doc = "Bits 0:63 - Represents the read-only 64-bit CLINT timer counter value."]
    #[inline(always)]
    pub fn utime(&self) -> crate::FieldReader<u64> {
        <crate::FieldReader<u64>>::new(self.bits)
    }
}
#[doc = "`UTIME` register"]
pub struct UTIME_SPEC;
unsafe impl crate::RegisterSpec for UTIME_SPEC {
    type Ux = u64;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
