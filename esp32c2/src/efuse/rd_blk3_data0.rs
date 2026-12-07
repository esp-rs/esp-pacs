#[doc = "Register `RD_BLK3_DATA0` reader"]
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
    #[doc = "Bits 0:31 - Store the first 32-bit of Block3."]
    #[inline(always)]
    pub fn blk3_data0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_BLK3_DATA0` register"]
pub struct RD_BLK3_DATA0_SPEC;
unsafe impl crate::RegisterSpec for RD_BLK3_DATA0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
