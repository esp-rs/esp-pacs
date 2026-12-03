#[doc = "Register `APB2OTP_BLK0_BACKUP4_W4` reader"]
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
    #[doc = "Bits 0:31 - Otp block0 backup4 word4 data."]
    #[inline(always)]
    pub fn apb2otp_block0_backup4_w4(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`APB2OTP_BLK0_BACKUP4_W4` register"]
pub struct APB2OTP_BLK0_BACKUP4_W4_SPEC;
unsafe impl crate::RegisterSpec for APB2OTP_BLK0_BACKUP4_W4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
