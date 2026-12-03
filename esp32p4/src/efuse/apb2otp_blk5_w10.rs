#[doc = "Register `APB2OTP_BLK5_W10` reader"]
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
    #[doc = "Bits 0:31 - Otp block5 word10 data."]
    #[inline(always)]
    pub fn apb2otp_block5_w10(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`APB2OTP_BLK5_W10` register"]
pub struct APB2OTP_BLK5_W10_SPEC;
unsafe impl crate::RegisterSpec for APB2OTP_BLK5_W10_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
