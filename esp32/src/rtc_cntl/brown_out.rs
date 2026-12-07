#[doc = "Register `BROWN_OUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BROWN_OUT` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn rtc_mem_pid_conf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn rtc_mem_crc_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:19"]
    #[inline(always)]
    pub fn rtc_mem_crc_addr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x07ff) as u16)
    }
    #[doc = "Bit 14 - enable close flash when brown out happens"]
    #[inline(always)]
    pub fn close_flash_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - enable power down RF when brown out happens"]
    #[inline(always)]
    pub fn pd_rf_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:25 - brown out reset wait cycles"]
    #[inline(always)]
    pub fn rst_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x03ff) as u16)
    }
    #[doc = "Bits 20:30"]
    #[inline(always)]
    pub fn rtc_mem_crc_len(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 20) & 0x07ff) as u16)
    }
    #[doc = "Bit 26 - enable brown out reset"]
    #[inline(always)]
    pub fn rst_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:29 - brown out threshold"]
    #[inline(always)]
    pub fn dbrown_out_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bit 30 - enable brown out"]
    #[inline(always)]
    pub fn ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - brown out detect"]
    #[inline(always)]
    pub fn det(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
    #[doc = "Bit 31"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn rtc_mem_pid_conf(&mut self) -> crate::FieldWriter<'_, BROWN_OUT_SPEC, 8> {
        <crate::FieldWriter<'_, BROWN_OUT_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn rtc_mem_crc_start(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:19"]
    #[inline(always)]
    pub fn rtc_mem_crc_addr(&mut self) -> crate::FieldWriter<'_, BROWN_OUT_SPEC, 11, u16> {
        <crate::FieldWriter<'_, BROWN_OUT_SPEC, 11, u16>>::new(self, 9)
    }
    #[doc = "Bit 14 - enable close flash when brown out happens"]
    #[inline(always)]
    pub fn close_flash_ena(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - enable power down RF when brown out happens"]
    #[inline(always)]
    pub fn pd_rf_ena(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:25 - brown out reset wait cycles"]
    #[inline(always)]
    pub fn rst_wait(&mut self) -> crate::FieldWriter<'_, BROWN_OUT_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BROWN_OUT_SPEC, 10, u16>>::new(self, 16)
    }
    #[doc = "Bits 20:30"]
    #[inline(always)]
    pub fn rtc_mem_crc_len(&mut self) -> crate::FieldWriter<'_, BROWN_OUT_SPEC, 11, u16> {
        <crate::FieldWriter<'_, BROWN_OUT_SPEC, 11, u16>>::new(self, 20)
    }
    #[doc = "Bit 26 - enable brown out reset"]
    #[inline(always)]
    pub fn rst_ena(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 27:29 - brown out threshold"]
    #[inline(always)]
    pub fn dbrown_out_thres(&mut self) -> crate::FieldWriter<'_, BROWN_OUT_SPEC, 3> {
        <crate::FieldWriter<'_, BROWN_OUT_SPEC, 3>>::new(self, 27)
    }
    #[doc = "Bit 30 - enable brown out"]
    #[inline(always)]
    pub fn ena(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rtc_mem_crc_finish(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 31)
    }
}
#[doc = "`BROWN_OUT` register"]
pub struct BROWN_OUT_SPEC;
unsafe impl crate::RegisterSpec for BROWN_OUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x13ff_0000;
}
