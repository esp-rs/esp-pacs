#[doc = "Register `IN` reader"]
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
    #[doc = "Bits 14:31 - GPIO0~17 input value"]
    #[inline(always)]
    pub fn next(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 14) & 0x0003_ffff)
    }
}
#[doc = "`IN` register"]
pub struct IN_SPEC;
unsafe impl crate::RegisterSpec for IN_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
