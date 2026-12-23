#[doc = "Register `CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Select which uart to connect with GDMA.\n\nValue on reset: 7"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum UART_SEL {
    #[doc = "0: Connect UHCI to UART0."]
    Uart0 = 0,
    #[doc = "1: Connect UHCI to UART1."]
    Uart1 = 1,
    #[doc = "2: Connect UHCI to UART2."]
    Uart2 = 2,
    #[doc = "3: Connect UHCI to UART3."]
    Uart3 = 3,
    #[doc = "4: Connect UHCI to UART4."]
    Uart4 = 4,
    #[doc = "7: No UART connected."]
    None  = 7,
}
impl From<UART_SEL> for u8 {
    #[inline(always)]
    fn from(variant: UART_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for UART_SEL {
    type Ux = u8;
}
impl crate::IsEnum for UART_SEL {}
impl crate::FieldReader<UART_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<UART_SEL> {
        match self.bits {
            0 => Some(UART_SEL::Uart0),
            1 => Some(UART_SEL::Uart1),
            2 => Some(UART_SEL::Uart2),
            3 => Some(UART_SEL::Uart3),
            4 => Some(UART_SEL::Uart4),
            7 => Some(UART_SEL::None),
            _ => None,
        }
    }
    #[doc = "Connect UHCI to UART0."]
    #[inline(always)]
    pub fn is_uart0(&self) -> bool {
        *self == UART_SEL::Uart0
    }
    #[doc = "Connect UHCI to UART1."]
    #[inline(always)]
    pub fn is_uart1(&self) -> bool {
        *self == UART_SEL::Uart1
    }
    #[doc = "Connect UHCI to UART2."]
    #[inline(always)]
    pub fn is_uart2(&self) -> bool {
        *self == UART_SEL::Uart2
    }
    #[doc = "Connect UHCI to UART3."]
    #[inline(always)]
    pub fn is_uart3(&self) -> bool {
        *self == UART_SEL::Uart3
    }
    #[doc = "Connect UHCI to UART4."]
    #[inline(always)]
    pub fn is_uart4(&self) -> bool {
        *self == UART_SEL::Uart4
    }
    #[doc = "No UART connected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == UART_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, UART_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Connect UHCI to UART0."]
    #[inline(always)]
    pub fn uart0(self) -> &'a mut REG::W {
        self.variant(UART_SEL::Uart0)
    }
    #[doc = "Connect UHCI to UART1."]
    #[inline(always)]
    pub fn uart1(self) -> &'a mut REG::W {
        self.variant(UART_SEL::Uart1)
    }
    #[doc = "Connect UHCI to UART2."]
    #[inline(always)]
    pub fn uart2(self) -> &'a mut REG::W {
        self.variant(UART_SEL::Uart2)
    }
    #[doc = "Connect UHCI to UART3."]
    #[inline(always)]
    pub fn uart3(self) -> &'a mut REG::W {
        self.variant(UART_SEL::Uart3)
    }
    #[doc = "Connect UHCI to UART4."]
    #[inline(always)]
    pub fn uart4(self) -> &'a mut REG::W {
        self.variant(UART_SEL::Uart4)
    }
    #[doc = "No UART connected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(UART_SEL::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Write 1 then write 0 to this bit to reset decode state machine."]
    #[inline(always)]
    pub fn tx_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 then write 0 to this bit to reset encode state machine."]
    #[inline(always)]
    pub fn rx_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - Select which uart to connect with GDMA."]
    #[inline(always)]
    pub fn uart_sel(&self) -> crate::FieldReader<UART_SEL> {
        <crate::FieldReader<UART_SEL>>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5 - Set this bit to separate the data frame using a special char."]
    #[inline(always)]
    pub fn seper_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to encode the data packet with a formatting header."]
    #[inline(always)]
    pub fn head_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to enable UHCI to receive the 16 bit CRC."]
    #[inline(always)]
    pub fn crc_rec_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - If this bit is set to 1 UHCI will end the payload receiving process when UART has been in idle state."]
    #[inline(always)]
    pub fn uart_idle_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - If this bit is set to 1 UHCI decoder receiving payload data is end when the receiving byte count has reached the specified value. The value is payload length indicated by UHCI packet header when UHCI_HEAD_EN is 1 or the value is configuration value when UHCI_HEAD_EN is 0. If this bit is set to 0 UHCI decoder receiving payload data is end when 0xc0 is received."]
    #[inline(always)]
    pub fn len_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set this bit to enable data integrity checking by appending a 16 bit CCITT-CRC to end of the payload."]
    #[inline(always)]
    pub fn encode_crc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - 1'b1: Force clock on for register. 1'b0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - If this bit is set to 1 UHCI will end payload receive process when NULL frame is received by UART."]
    #[inline(always)]
    pub fn uart_rx_brk_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 then write 0 to this bit to reset decode state machine."]
    #[inline(always)]
    pub fn tx_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 then write 0 to this bit to reset encode state machine."]
    #[inline(always)]
    pub fn rx_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4 - Select which uart to connect with GDMA."]
    #[inline(always)]
    pub fn uart_sel(&mut self) -> crate::FieldWriter<'_, CONF0_SPEC, 3, UART_SEL> {
        <crate::FieldWriter<'_, CONF0_SPEC, 3, UART_SEL>>::new(self, 2)
    }
    #[doc = "Bit 5 - Set this bit to separate the data frame using a special char."]
    #[inline(always)]
    pub fn seper_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to encode the data packet with a formatting header."]
    #[inline(always)]
    pub fn head_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to enable UHCI to receive the 16 bit CRC."]
    #[inline(always)]
    pub fn crc_rec_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - If this bit is set to 1 UHCI will end the payload receiving process when UART has been in idle state."]
    #[inline(always)]
    pub fn uart_idle_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - If this bit is set to 1 UHCI decoder receiving payload data is end when the receiving byte count has reached the specified value. The value is payload length indicated by UHCI packet header when UHCI_HEAD_EN is 1 or the value is configuration value when UHCI_HEAD_EN is 0. If this bit is set to 0 UHCI decoder receiving payload data is end when 0xc0 is received."]
    #[inline(always)]
    pub fn len_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to enable data integrity checking by appending a 16 bit CCITT-CRC to end of the payload."]
    #[inline(always)]
    pub fn encode_crc_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - 1'b1: Force clock on for register. 1'b0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - If this bit is set to 1 UHCI will end payload receive process when NULL frame is received by UART."]
    #[inline(always)]
    pub fn uart_rx_brk_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 12)
    }
}
#[doc = "`CONF0` register"]
pub struct CONF0_SPEC;
unsafe impl crate::RegisterSpec for CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x06fc;
}
