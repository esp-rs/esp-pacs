#[doc = "Register `RD_REPEAT_ERR4` reader"]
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
    #[doc = "Bits 0:23 - If any bit in RPT4_RESERVED4 is 1, there is a programming error in EFUSE_RPT4_RESERVED4."]
    #[inline(always)]
    pub fn rpt4_reserved4_err(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
#[doc = "`RD_REPEAT_ERR4` register"]
pub struct RD_REPEAT_ERR4_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_ERR4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
