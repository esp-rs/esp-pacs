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
#[doc = "Configures to select which uart to connect with UHCI.\\\\ 0: UART0\\\\ 1: UART1\\\\\n\nValue on reset: 7"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum UART_SEL {
    #[doc = "0: Connect to UART0."]
    Uart0 = 0,
    #[doc = "1: Connect to UART1."]
    Uart1 = 1,
    #[doc = "2: Connect to UART2."]
    Uart2 = 2,
    #[doc = "3: Connect to UART3."]
    Uart3 = 3,
    #[doc = "7: No UART connected (reset default)."]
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
            7 => Some(UART_SEL::None),
            _ => None,
        }
    }
    #[doc = "Connect to UART0."]
    #[inline(always)]
    pub fn is_uart0(&self) -> bool {
        *self == UART_SEL::Uart0
    }
    #[doc = "Connect to UART1."]
    #[inline(always)]
    pub fn is_uart1(&self) -> bool {
        *self == UART_SEL::Uart1
    }
    #[doc = "Connect to UART2."]
    #[inline(always)]
    pub fn is_uart2(&self) -> bool {
        *self == UART_SEL::Uart2
    }
    #[doc = "Connect to UART3."]
    #[inline(always)]
    pub fn is_uart3(&self) -> bool {
        *self == UART_SEL::Uart3
    }
    #[doc = "No UART connected (reset default)."]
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
    #[doc = "Connect to UART0."]
    #[inline(always)]
    pub fn uart0(self) -> &'a mut REG::W {
        self.variant(UART_SEL::Uart0)
    }
    #[doc = "Connect to UART1."]
    #[inline(always)]
    pub fn uart1(self) -> &'a mut REG::W {
        self.variant(UART_SEL::Uart1)
    }
    #[doc = "Connect to UART2."]
    #[inline(always)]
    pub fn uart2(self) -> &'a mut REG::W {
        self.variant(UART_SEL::Uart2)
    }
    #[doc = "Connect to UART3."]
    #[inline(always)]
    pub fn uart3(self) -> &'a mut REG::W {
        self.variant(UART_SEL::Uart3)
    }
    #[doc = "No UART connected (reset default)."]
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
    #[doc = "Bit 0 - Write 1 and then write 0 to reset the decoder state machine."]
    #[inline(always)]
    pub fn tx_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 and then write 0 to reset the encoder state machine."]
    #[inline(always)]
    pub fn rx_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - Configures to select which uart to connect with UHCI.\\\\ 0: UART0\\\\ 1: UART1\\\\"]
    #[inline(always)]
    pub fn uart_sel(&self) -> crate::FieldReader<UART_SEL> {
        <crate::FieldReader<UART_SEL>>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5 - Configures whether or not to separate the data frame with a special character.\\\\ 0: Not separate\\\\ 1: Separate\\\\"]
    #[inline(always)]
    pub fn seper_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to encode the data packet with a formatting header.\\\\ 0: Not use formatting header\\\\ 1: Use formatting header\\\\"]
    #[inline(always)]
    pub fn head_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to enable the reception of the 16-bit CRC.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn crc_rec_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to stop receiving data when UART is idle.\\\\ 0: Not stop\\\\ 1: Stop\\\\"]
    #[inline(always)]
    pub fn uart_idle_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures when the UHCI decoder stops receiving data.\\\\ 0: Stops after receiving 0xC0\\\\ 1: Stops when the number of received data bytes reach the specified value. When UHCI_HEAD_EN is 1, the specified value is the data length indicated by the UHCI packet header. when UHCI_HEAD_EN is 0, the specified value is the configured value.\\\\"]
    #[inline(always)]
    pub fn len_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures whether or not to enable data integrity check by appending a 16 bit CCITT-CRC to the end of the data.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn encode_crc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures clock gating.\\\\ 0: Support clock only when the application writes registers.\\\\ 1: Always force the clock on for registers.\\\\"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures whether or not to stop UHCI from receiving data after UART has received a NULL frame.\\\\ 0: Not stop\\\\ 1: Stop\\\\"]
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
    #[doc = "Bit 0 - Write 1 and then write 0 to reset the decoder state machine."]
    #[inline(always)]
    pub fn tx_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 and then write 0 to reset the encoder state machine."]
    #[inline(always)]
    pub fn rx_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4 - Configures to select which uart to connect with UHCI.\\\\ 0: UART0\\\\ 1: UART1\\\\"]
    #[inline(always)]
    pub fn uart_sel(&mut self) -> crate::FieldWriter<'_, CONF0_SPEC, 3, UART_SEL> {
        <crate::FieldWriter<'_, CONF0_SPEC, 3, UART_SEL>>::new(self, 2)
    }
    #[doc = "Bit 5 - Configures whether or not to separate the data frame with a special character.\\\\ 0: Not separate\\\\ 1: Separate\\\\"]
    #[inline(always)]
    pub fn seper_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to encode the data packet with a formatting header.\\\\ 0: Not use formatting header\\\\ 1: Use formatting header\\\\"]
    #[inline(always)]
    pub fn head_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to enable the reception of the 16-bit CRC.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn crc_rec_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to stop receiving data when UART is idle.\\\\ 0: Not stop\\\\ 1: Stop\\\\"]
    #[inline(always)]
    pub fn uart_idle_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures when the UHCI decoder stops receiving data.\\\\ 0: Stops after receiving 0xC0\\\\ 1: Stops when the number of received data bytes reach the specified value. When UHCI_HEAD_EN is 1, the specified value is the data length indicated by the UHCI packet header. when UHCI_HEAD_EN is 0, the specified value is the configured value.\\\\"]
    #[inline(always)]
    pub fn len_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to enable data integrity check by appending a 16 bit CCITT-CRC to the end of the data.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn encode_crc_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures clock gating.\\\\ 0: Support clock only when the application writes registers.\\\\ 1: Always force the clock on for registers.\\\\"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether or not to stop UHCI from receiving data after UART has received a NULL frame.\\\\ 0: Not stop\\\\ 1: Stop\\\\"]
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
