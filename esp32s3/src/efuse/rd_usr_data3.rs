#[doc = "Register `RD_USR_DATA3` reader"]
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
    #[doc = "Bits 0:31 - Stores the third 32 bits of BLOCK3 (user)."]
    #[inline(always)]
    pub fn usr_data3(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_USR_DATA3` register"]
pub struct RD_USR_DATA3_SPEC;
unsafe impl crate::RegisterSpec for RD_USR_DATA3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
