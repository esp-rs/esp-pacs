#[doc = "Register `CRC_DATA` reader"]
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
    #[doc = "Bits 0:31 - sw read crc random data"]
    #[inline(always)]
    pub fn sw_crc_random_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CRC_DATA` register"]
pub struct CRC_DATA_SPEC;
unsafe impl crate::RegisterSpec for CRC_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
