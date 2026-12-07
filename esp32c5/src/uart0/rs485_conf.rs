#[doc = "Register `RS485_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RS485_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable RS485 mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rs485_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to add a turnaround delay of 1 bit before the start bit.\\\\ 0: Not add\\\\ 1: Add\\\\"]
    #[inline(always)]
    pub fn dl0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to add a turnaround delay of 1 bit after the stop bit.\\\\ 0: Not add\\\\ 1: Add\\\\"]
    #[inline(always)]
    pub fn dl1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to enable the receiver for data reception when the transmitter is transmitting data in RS485 mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rs485tx_rx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to enable the RS485 transmitter for data transmission when the RS485 receiver is busy.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rs485rxby_tx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures the delay of internal data signals in the receiver.\\\\Measurement unit: bit time (the time to transmit 1 bit).."]
    #[inline(always)]
    pub fn rs485_rx_dly_num(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:9 - Configures the delay of internal data signals in the transmitter.\\\\Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn rs485_tx_dly_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable RS485 mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rs485_en(&mut self) -> crate::BitWriter<'_, RS485_CONF_SPEC> {
        <crate::BitWriter<'_, RS485_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to add a turnaround delay of 1 bit before the start bit.\\\\ 0: Not add\\\\ 1: Add\\\\"]
    #[inline(always)]
    pub fn dl0_en(&mut self) -> crate::BitWriter<'_, RS485_CONF_SPEC> {
        <crate::BitWriter<'_, RS485_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to add a turnaround delay of 1 bit after the stop bit.\\\\ 0: Not add\\\\ 1: Add\\\\"]
    #[inline(always)]
    pub fn dl1_en(&mut self) -> crate::BitWriter<'_, RS485_CONF_SPEC> {
        <crate::BitWriter<'_, RS485_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to enable the receiver for data reception when the transmitter is transmitting data in RS485 mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rs485tx_rx_en(&mut self) -> crate::BitWriter<'_, RS485_CONF_SPEC> {
        <crate::BitWriter<'_, RS485_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether to enable the RS485 transmitter for data transmission when the RS485 receiver is busy.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rs485rxby_tx_en(&mut self) -> crate::BitWriter<'_, RS485_CONF_SPEC> {
        <crate::BitWriter<'_, RS485_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures the delay of internal data signals in the receiver.\\\\Measurement unit: bit time (the time to transmit 1 bit).."]
    #[inline(always)]
    pub fn rs485_rx_dly_num(&mut self) -> crate::BitWriter<'_, RS485_CONF_SPEC> {
        <crate::BitWriter<'_, RS485_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:9 - Configures the delay of internal data signals in the transmitter.\\\\Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn rs485_tx_dly_num(&mut self) -> crate::FieldWriter<'_, RS485_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, RS485_CONF_SPEC, 4>>::new(self, 6)
    }
}
#[doc = "`RS485_CONF` register"]
pub struct RS485_CONF_SPEC;
unsafe impl crate::RegisterSpec for RS485_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
