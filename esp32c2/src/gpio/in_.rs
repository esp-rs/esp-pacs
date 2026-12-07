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
    #[doc = "Bits 0:24 - GPIO input register for GPIO0-24"]
    #[inline(always)]
    pub fn data_next(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x01ff_ffff)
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
