#[doc = "Register `CONF_CHAN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF_CHAN` writer"]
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
    #[doc = "Bits 0:2 - I2S transmitter channel mode configuration bits."]
    #[inline(always)]
    pub fn tx_chan_mod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:4 - I2S receiver channel mode configuration bits."]
    #[inline(always)]
    pub fn rx_chan_mod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - I2S transmitter channel mode configuration bits."]
    #[inline(always)]
    pub fn tx_chan_mod(&mut self) -> crate::FieldWriter<'_, CONF_CHAN_SPEC, 3> {
        <crate::FieldWriter<'_, CONF_CHAN_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:4 - I2S receiver channel mode configuration bits."]
    #[inline(always)]
    pub fn rx_chan_mod(&mut self) -> crate::FieldWriter<'_, CONF_CHAN_SPEC, 2> {
        <crate::FieldWriter<'_, CONF_CHAN_SPEC, 2>>::new(self, 3)
    }
}
#[doc = "`CONF_CHAN` register"]
pub struct CONF_CHAN_SPEC;
unsafe impl crate::RegisterSpec for CONF_CHAN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
