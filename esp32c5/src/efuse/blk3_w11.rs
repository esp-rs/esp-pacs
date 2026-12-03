#[doc = "Register `BLK3_W11` reader"]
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
    #[doc = "Bits 0:31 - Otp block3 word11 data."]
    #[inline(always)]
    pub fn block3_w11(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`BLK3_W11` register"]
pub struct BLK3_W11_SPEC;
unsafe impl crate::RegisterSpec for BLK3_W11_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
