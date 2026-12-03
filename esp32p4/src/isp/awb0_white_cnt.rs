#[doc = "Register `AWB0_WHITE_CNT` reader"]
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
    #[doc = "Bits 0:23 - this field configures number of white point detected of algo0"]
    #[inline(always)]
    pub fn awb0_white_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
#[doc = "`AWB0_WHITE_CNT` register"]
pub struct AWB0_WHITE_CNT_SPEC;
unsafe impl crate::RegisterSpec for AWB0_WHITE_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
