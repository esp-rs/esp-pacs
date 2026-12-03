#[doc = "Register `MTIME` reader"]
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
    #[doc = "Bits 0:63 - Represents the current value of the system counter."]
    #[inline(always)]
    pub fn mtime(&self) -> crate::FieldReader<u64> {
        <crate::FieldReader<u64>>::new(self.bits)
    }
}
#[doc = "`MTIME` register"]
pub struct MTIME_SPEC;
unsafe impl crate::RegisterSpec for MTIME_SPEC {
    type Ux = u64;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
