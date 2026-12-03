#[doc = "Register `SAMPLE_RATE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAMPLE_RATE_CONF` writer"]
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
    #[doc = "Bits 0:5 - Bit clock configuration bits in transmitter mode."]
    #[inline(always)]
    pub fn tx_bck_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - Bit clock configuration bits in receiver mode."]
    #[inline(always)]
    pub fn rx_bck_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:17 - Set the bits to configure bit length of I2S transmitter channel, the value of which can only be 8, 16, 24 and 32."]
    #[inline(always)]
    pub fn tx_bits_mod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x3f) as u8)
    }
    #[doc = "Bits 18:23 - Set the bits to configure bit length of I2S receiver channel, the value of which can only be 8, 16, 24 and 32."]
    #[inline(always)]
    pub fn rx_bits_mod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Bit clock configuration bits in transmitter mode."]
    #[inline(always)]
    pub fn tx_bck_div_num(&mut self) -> crate::FieldWriter<'_, SAMPLE_RATE_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SAMPLE_RATE_CONF_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11 - Bit clock configuration bits in receiver mode."]
    #[inline(always)]
    pub fn rx_bck_div_num(&mut self) -> crate::FieldWriter<'_, SAMPLE_RATE_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SAMPLE_RATE_CONF_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:17 - Set the bits to configure bit length of I2S transmitter channel, the value of which can only be 8, 16, 24 and 32."]
    #[inline(always)]
    pub fn tx_bits_mod(&mut self) -> crate::FieldWriter<'_, SAMPLE_RATE_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SAMPLE_RATE_CONF_SPEC, 6>>::new(self, 12)
    }
    #[doc = "Bits 18:23 - Set the bits to configure bit length of I2S receiver channel, the value of which can only be 8, 16, 24 and 32."]
    #[inline(always)]
    pub fn rx_bits_mod(&mut self) -> crate::FieldWriter<'_, SAMPLE_RATE_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SAMPLE_RATE_CONF_SPEC, 6>>::new(self, 18)
    }
}
#[doc = "`SAMPLE_RATE_CONF` register"]
pub struct SAMPLE_RATE_CONF_SPEC;
unsafe impl crate::RegisterSpec for SAMPLE_RATE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0041_0186;
}
