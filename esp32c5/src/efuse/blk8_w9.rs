#[doc = "Register `BLK8_W9` reader"]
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
    #[doc = "Bits 0:31 - Otp block8 word9 data."]
    #[inline(always)]
    pub fn block8_w9(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`BLK8_W9` register"]
pub struct BLK8_W9_SPEC;
unsafe impl crate::RegisterSpec for BLK8_W9_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
