#[doc = "Register `M3_EXCEPTION_INFO1` reader"]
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
    #[doc = "Bits 0:31 - Represents exception addr."]
    #[inline(always)]
    pub fn m3_exception_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`M3_EXCEPTION_INFO1` register"]
pub struct M3_EXCEPTION_INFO1_SPEC;
unsafe impl crate::RegisterSpec for M3_EXCEPTION_INFO1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
