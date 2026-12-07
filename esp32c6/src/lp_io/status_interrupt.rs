#[doc = "Register `STATUS_INTERRUPT` reader"]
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
    #[doc = "Bits 0:7 - need des"]
    #[inline(always)]
    pub fn next(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
#[doc = "`STATUS_INTERRUPT` register"]
pub struct STATUS_INTERRUPT_SPEC;
unsafe impl crate::RegisterSpec for STATUS_INTERRUPT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
