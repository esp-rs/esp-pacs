#[doc = "Register `BLK0_RDATA0` reader"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn rd_efuse_wr_dis(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn rd_efuse_rd_dis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:26"]
    #[inline(always)]
    pub fn rd_flash_crypt_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x7f) as u8)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn rd_uart_download_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn reserved_0_28(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "`BLK0_RDATA0` register"]
pub struct BLK0_RDATA0_SPEC;
unsafe impl crate::RegisterSpec for BLK0_RDATA0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
