#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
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
    #[doc = "Bits 0:4 - sel noise source"]
    #[inline(always)]
    pub fn noise_source_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - sel noise pos"]
    #[inline(always)]
    pub fn noise_pos_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:18 - parameter"]
    #[inline(always)]
    pub fn repetition_value_c(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x01ff) as u16)
    }
    #[doc = "Bits 19:27 - parameter"]
    #[inline(always)]
    pub fn adpative_value_c(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 19) & 0x01ff) as u16)
    }
    #[doc = "Bit 29 - standart and nonstandart output"]
    #[inline(always)]
    pub fn random_output_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - standart and nonstandart output"]
    #[inline(always)]
    pub fn noise_crc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 1: enable rng sample loop"]
    #[inline(always)]
    pub fn sample_enable(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:4 - sel noise source"]
    #[inline(always)]
    pub fn noise_source_sel(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 5> {
        <crate::FieldWriter<'_, CONF_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9 - sel noise pos"]
    #[inline(always)]
    pub fn noise_pos_sel(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 5> {
        <crate::FieldWriter<'_, CONF_SPEC, 5>>::new(self, 5)
    }
    #[doc = "Bits 10:18 - parameter"]
    #[inline(always)]
    pub fn repetition_value_c(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 9, u16> {
        <crate::FieldWriter<'_, CONF_SPEC, 9, u16>>::new(self, 10)
    }
    #[doc = "Bits 19:27 - parameter"]
    #[inline(always)]
    pub fn adpative_value_c(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 9, u16> {
        <crate::FieldWriter<'_, CONF_SPEC, 9, u16>>::new(self, 19)
    }
    #[doc = "Bit 28 - fifo_reset"]
    #[inline(always)]
    pub fn fifo_reset(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - standart and nonstandart output"]
    #[inline(always)]
    pub fn random_output_mode(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - standart and nonstandart output"]
    #[inline(always)]
    pub fn noise_crc_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 1: enable rng sample loop"]
    #[inline(always)]
    pub fn sample_enable(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_0000;
}
