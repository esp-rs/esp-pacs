#[doc = "Register `CONF_SIGLE_DATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF_SIGLE_DATA` writer"]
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
    #[doc = "Bits 0:31 - The right channel or left channel transmits constant value stored in this register according to I2S_TX_CHAN_MOD and I2S_TX_MSB_RIGHT."]
    #[inline(always)]
    pub fn sigle_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - The right channel or left channel transmits constant value stored in this register according to I2S_TX_CHAN_MOD and I2S_TX_MSB_RIGHT."]
    #[inline(always)]
    pub fn sigle_data(&mut self) -> crate::FieldWriter<'_, CONF_SIGLE_DATA_SPEC, 32, u32> {
        <crate::FieldWriter<'_, CONF_SIGLE_DATA_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`CONF_SIGLE_DATA` register"]
pub struct CONF_SIGLE_DATA_SPEC;
unsafe impl crate::RegisterSpec for CONF_SIGLE_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
