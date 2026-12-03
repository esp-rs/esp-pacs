#[doc = "Register `MEM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_CONF` writer"]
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
    #[doc = "Bits 1:3 - This register is used to configure the amount of RAM allocated for RX FIFO. The default number is 128 bytes."]
    #[inline(always)]
    pub fn rx_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bits 4:6 - This register is used to configure the amount of RAM allocated for TX FIFO. The default number is 128 bytes."]
    #[inline(always)]
    pub fn tx_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 7:15 - This register is used to configure the maximum amount of data bytes that can be received when hardware flow control works."]
    #[inline(always)]
    pub fn rx_flow_thrhd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 7) & 0x01ff) as u16)
    }
    #[doc = "Bits 16:25 - This register is used to configure the threshold time that the receiver takes to receive one byte, in the unit of bit time (the time it takes to transfer one bit). The UART_RXFIFO_TOUT_INT interrupt will be triggered when the receiver takes more time to receive one byte with UART RX_TOUT_EN set to 1."]
    #[inline(always)]
    pub fn rx_tout_thrhd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x03ff) as u16)
    }
    #[doc = "Bit 26 - Set this bit to force power down UART RAM."]
    #[inline(always)]
    pub fn mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Set this bit to force power up UART RAM."]
    #[inline(always)]
    pub fn mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 1:3 - This register is used to configure the amount of RAM allocated for RX FIFO. The default number is 128 bytes."]
    #[inline(always)]
    pub fn rx_size(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 1)
    }
    #[doc = "Bits 4:6 - This register is used to configure the amount of RAM allocated for TX FIFO. The default number is 128 bytes."]
    #[inline(always)]
    pub fn tx_size(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bits 7:15 - This register is used to configure the maximum amount of data bytes that can be received when hardware flow control works."]
    #[inline(always)]
    pub fn rx_flow_thrhd(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 9, u16> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 9, u16>>::new(self, 7)
    }
    #[doc = "Bits 16:25 - This register is used to configure the threshold time that the receiver takes to receive one byte, in the unit of bit time (the time it takes to transfer one bit). The UART_RXFIFO_TOUT_INT interrupt will be triggered when the receiver takes more time to receive one byte with UART RX_TOUT_EN set to 1."]
    #[inline(always)]
    pub fn rx_tout_thrhd(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 10, u16>>::new(self, 16)
    }
    #[doc = "Bit 26 - Set this bit to force power down UART RAM."]
    #[inline(always)]
    pub fn mem_force_pd(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Set this bit to force power up UART RAM."]
    #[inline(always)]
    pub fn mem_force_pu(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 27)
    }
}
#[doc = "`MEM_CONF` register"]
pub struct MEM_CONF_SPEC;
unsafe impl crate::RegisterSpec for MEM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x000a_0012;
}
