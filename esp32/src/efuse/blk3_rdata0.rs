#[doc = "Register `BLK3_RDATA0` reader"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn rd_custom_mac_crc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:31"]
    #[inline(always)]
    pub fn rd_custom_mac(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
#[doc = "`BLK3_RDATA0` register"]
pub struct BLK3_RDATA0_SPEC;
unsafe impl crate::RegisterSpec for BLK3_RDATA0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
