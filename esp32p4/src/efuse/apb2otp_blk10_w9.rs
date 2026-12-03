#[doc = "Register `APB2OTP_BLK10_W9` reader"]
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
    #[doc = "Bits 0:31 - Otp block10 word9 data."]
    #[inline(always)]
    pub fn apb2otp_block10_w9(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`APB2OTP_BLK10_W9` register"]
pub struct APB2OTP_BLK10_W9_SPEC;
unsafe impl crate::RegisterSpec for APB2OTP_BLK10_W9_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
