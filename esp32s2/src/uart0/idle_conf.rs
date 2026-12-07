#[doc = "Register `IDLE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IDLE_CONF` writer"]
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
    #[doc = "Bits 0:9 - A frame end signal is generated when the receiver takes more time to receive one byte data than this register's value, in the unit of bit time (the time it takes to transfer one bit)."]
    #[inline(always)]
    pub fn rx_idle_thrhd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - This register is used to configure the duration time between transfers, in the unit of bit time (the time it takes to transfer one bit)."]
    #[inline(always)]
    pub fn tx_idle_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x03ff) as u16)
    }
    #[doc = "Bits 20:27 - This register is used to configure the number of 0 to be sent after the process of sending data is done. It is active when UART_TXD_BRK is set to 1."]
    #[inline(always)]
    pub fn tx_brk_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - A frame end signal is generated when the receiver takes more time to receive one byte data than this register's value, in the unit of bit time (the time it takes to transfer one bit)."]
    #[inline(always)]
    pub fn rx_idle_thrhd(&mut self) -> crate::FieldWriter<'_, IDLE_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, IDLE_CONF_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:19 - This register is used to configure the duration time between transfers, in the unit of bit time (the time it takes to transfer one bit)."]
    #[inline(always)]
    pub fn tx_idle_num(&mut self) -> crate::FieldWriter<'_, IDLE_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, IDLE_CONF_SPEC, 10, u16>>::new(self, 10)
    }
    #[doc = "Bits 20:27 - This register is used to configure the number of 0 to be sent after the process of sending data is done. It is active when UART_TXD_BRK is set to 1."]
    #[inline(always)]
    pub fn tx_brk_num(&mut self) -> crate::FieldWriter<'_, IDLE_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, IDLE_CONF_SPEC, 8>>::new(self, 20)
    }
}
#[doc = "`IDLE_CONF` register"]
pub struct IDLE_CONF_SPEC;
unsafe impl crate::RegisterSpec for IDLE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00a4_0100;
}
