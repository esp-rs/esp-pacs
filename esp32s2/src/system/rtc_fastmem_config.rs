#[doc = "Register `RTC_FASTMEM_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_FASTMEM_CONFIG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 8 - Set this bit to start the CRC of RTC memory."]
    #[inline(always)]
    pub fn rtc_mem_crc_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:19 - This field is used to set address of RTC memory for CRC."]
    #[inline(always)]
    pub fn rtc_mem_crc_addr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x07ff) as u16)
    }
    #[doc = "Bits 20:30 - This field is used to set length of RTC memory for CRC based on start address."]
    #[inline(always)]
    pub fn rtc_mem_crc_len(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 20) & 0x07ff) as u16)
    }
    #[doc = "Bit 31 - This bit stores the status of RTC memory CRC. High level means finished while low level means not finished."]
    #[inline(always)]
    pub fn rtc_mem_crc_finish(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 8 - Set this bit to start the CRC of RTC memory."]
    #[inline(always)]
    pub fn rtc_mem_crc_start(&mut self) -> crate::BitWriter<'_, RTC_FASTMEM_CONFIG_SPEC> {
        <crate::BitWriter<'_, RTC_FASTMEM_CONFIG_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:19 - This field is used to set address of RTC memory for CRC."]
    #[inline(always)]
    pub fn rtc_mem_crc_addr(&mut self) -> crate::FieldWriter<'_, RTC_FASTMEM_CONFIG_SPEC, 11, u16> {
        <crate::FieldWriter<'_, RTC_FASTMEM_CONFIG_SPEC, 11, u16>>::new(self, 9)
    }
    #[doc = "Bits 20:30 - This field is used to set length of RTC memory for CRC based on start address."]
    #[inline(always)]
    pub fn rtc_mem_crc_len(&mut self) -> crate::FieldWriter<'_, RTC_FASTMEM_CONFIG_SPEC, 11, u16> {
        <crate::FieldWriter<'_, RTC_FASTMEM_CONFIG_SPEC, 11, u16>>::new(self, 20)
    }
}
#[doc = "`RTC_FASTMEM_CONFIG` register"]
pub struct RTC_FASTMEM_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for RTC_FASTMEM_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7ff0_0000;
}
