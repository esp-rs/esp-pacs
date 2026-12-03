#[doc = "Register `RD_KEY1_DATA%s` reader"]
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
    #[doc = "Bits 0:31 - Represents the zeroth 32-bit of key1."]
    #[inline(always)]
    pub fn key1_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_KEY1_DATA%s` register"]
pub struct RD_KEY1_DATA_SPEC;
unsafe impl crate::RegisterSpec for RD_KEY1_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
