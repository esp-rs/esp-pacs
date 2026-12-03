#[doc = "Register `DECODE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DECODE_CONF` writer"]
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
    #[doc = "Bits 0:15 - configure restart interval in DRI marker when decode"]
    #[inline(always)]
    pub fn restart_interval(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - configure number of components in frame when decode"]
    #[inline(always)]
    pub fn component_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - software decode dht table enable"]
    #[inline(always)]
    pub fn sw_dht_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - Configure the byte number to check next sos marker in the multi-scan picture after one scan is decoded down. The real check number is reg_sos_check_byte_num+1"]
    #[inline(always)]
    pub fn sos_check_byte_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - Configure the byte number to check next rst marker after one rst interval is decoded down. The real check number is reg_rst_check_byte_num+1"]
    #[inline(always)]
    pub fn rst_check_byte_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 29 - reserved for decoder"]
    #[inline(always)]
    pub fn multi_scan_err_check(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - reserved for decoder"]
    #[inline(always)]
    pub fn dezigzag_ready_ctl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - configure restart interval in DRI marker when decode"]
    #[inline(always)]
    pub fn restart_interval(&mut self) -> crate::FieldWriter<'_, DECODE_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DECODE_CONF_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:23 - configure number of components in frame when decode"]
    #[inline(always)]
    pub fn component_num(&mut self) -> crate::FieldWriter<'_, DECODE_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, DECODE_CONF_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 25:26 - Configure the byte number to check next sos marker in the multi-scan picture after one scan is decoded down. The real check number is reg_sos_check_byte_num+1"]
    #[inline(always)]
    pub fn sos_check_byte_num(&mut self) -> crate::FieldWriter<'_, DECODE_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, DECODE_CONF_SPEC, 2>>::new(self, 25)
    }
    #[doc = "Bits 27:28 - Configure the byte number to check next rst marker after one rst interval is decoded down. The real check number is reg_rst_check_byte_num+1"]
    #[inline(always)]
    pub fn rst_check_byte_num(&mut self) -> crate::FieldWriter<'_, DECODE_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, DECODE_CONF_SPEC, 2>>::new(self, 27)
    }
    #[doc = "Bit 29 - reserved for decoder"]
    #[inline(always)]
    pub fn multi_scan_err_check(&mut self) -> crate::BitWriter<'_, DECODE_CONF_SPEC> {
        <crate::BitWriter<'_, DECODE_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - reserved for decoder"]
    #[inline(always)]
    pub fn dezigzag_ready_ctl(&mut self) -> crate::BitWriter<'_, DECODE_CONF_SPEC> {
        <crate::BitWriter<'_, DECODE_CONF_SPEC>>::new(self, 30)
    }
}
#[doc = "`DECODE_CONF` register"]
pub struct DECODE_CONF_SPEC;
unsafe impl crate::RegisterSpec for DECODE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x5f03_0000;
}
