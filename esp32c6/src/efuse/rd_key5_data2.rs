#[doc = "Register `RD_KEY5_DATA2` reader"]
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
    #[doc = "Bits 0:31 - Stores the second 32 bits of KEY5."]
    #[inline(always)]
    pub fn key5_data2(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_KEY5_DATA2` register"]
pub struct RD_KEY5_DATA2_SPEC;
unsafe impl crate::RegisterSpec for RD_KEY5_DATA2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
