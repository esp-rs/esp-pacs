#[doc = "Register `RD_USR_DATA%s` reader"]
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
    #[doc = "Bits 0:31 - Represents the zeroth 32-bit of block3 (user)."]
    #[inline(always)]
    pub fn usr_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_USR_DATA%s` register"]
pub struct RD_USR_DATA_SPEC;
unsafe impl crate::RegisterSpec for RD_USR_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
