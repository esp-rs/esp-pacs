#[doc = "Register `RTC_FASTMEM_CRC` reader"]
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
    #[doc = "Bits 0:31 - This field stores the CRC result of RTC memory."]
    #[inline(always)]
    pub fn rtc_mem_crc_res(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RTC_FASTMEM_CRC` register"]
pub struct RTC_FASTMEM_CRC_SPEC;
unsafe impl crate::RegisterSpec for RTC_FASTMEM_CRC_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
