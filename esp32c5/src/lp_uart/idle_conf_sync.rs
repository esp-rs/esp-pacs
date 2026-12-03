#[doc = "Register `IDLE_CONF_SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IDLE_CONF_SYNC` writer"]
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
    #[doc = "Bits 0:9 - Configures the threshold to generate a frame end signal when the receiver takes more time to receive one data byte data.\\\\Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn rx_idle_thrhd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - Configures the interval between two data transfers.\\\\Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn tx_idle_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - Configures the threshold to generate a frame end signal when the receiver takes more time to receive one data byte data.\\\\Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn rx_idle_thrhd(&mut self) -> crate::FieldWriter<'_, IDLE_CONF_SYNC_SPEC, 10, u16> {
        <crate::FieldWriter<'_, IDLE_CONF_SYNC_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:19 - Configures the interval between two data transfers.\\\\Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn tx_idle_num(&mut self) -> crate::FieldWriter<'_, IDLE_CONF_SYNC_SPEC, 10, u16> {
        <crate::FieldWriter<'_, IDLE_CONF_SYNC_SPEC, 10, u16>>::new(self, 10)
    }
}
#[doc = "`IDLE_CONF_SYNC` register"]
pub struct IDLE_CONF_SYNC_SPEC;
unsafe impl crate::RegisterSpec for IDLE_CONF_SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0004_0100;
}
