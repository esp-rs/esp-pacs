#[doc = "Register `RD_REPEAT_DATA_ERR7` reader"]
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
    #[doc = "Bits 0:15 - Represents the programming error of EFUSE_REPEAT7_RSVD"]
    #[inline(always)]
    pub fn repeat7_rsvd_err(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`RD_REPEAT_DATA_ERR7` register"]
pub struct RD_REPEAT_DATA_ERR7_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA_ERR7_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
