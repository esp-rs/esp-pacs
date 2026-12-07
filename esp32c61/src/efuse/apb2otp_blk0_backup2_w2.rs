#[doc = "Register `APB2OTP_BLK0_BACKUP2_W2` reader"]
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
    #[doc = "Bits 0:31 - Otp block0 backup2 word2 data."]
    #[inline(always)]
    pub fn apb2otp_block0_backup2_w2(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`APB2OTP_BLK0_BACKUP2_W2` register"]
pub struct APB2OTP_BLK0_BACKUP2_W2_SPEC;
unsafe impl crate::RegisterSpec for APB2OTP_BLK0_BACKUP2_W2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
