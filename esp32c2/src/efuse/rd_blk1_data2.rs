#[doc = "Register `RD_BLK1_DATA2` reader"]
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
    #[doc = "Bits 0:23 - Stores the bits \\[64:87\\] of system data."]
    #[inline(always)]
    pub fn system_data2(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
#[doc = "`RD_BLK1_DATA2` register"]
pub struct RD_BLK1_DATA2_SPEC;
unsafe impl crate::RegisterSpec for RD_BLK1_DATA2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
