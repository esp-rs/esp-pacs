#[doc = "Register `RD_REPEAT_DATA_ERR4` reader"]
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
    #[doc = "Bits 0:23 - Represents the programming error of EFUSE_RD_REPEAT_DATA4"]
    #[inline(always)]
    pub fn rd_repeat_data4_err(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
#[doc = "`RD_REPEAT_DATA_ERR4` register"]
pub struct RD_REPEAT_DATA_ERR4_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA_ERR4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
