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
#[doc = "This register is used to specify the generation mode of UHCI_OUT_EOF_INT interrupt. 1: When DMA has popped all data from FIFO. 0: When AHB has pushed all data to FIFO.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OUT_EOF_MODE {
    #[doc = "0: Generate EOF when AHB has pushed all data to FIFO."]
    OnPush = 0,
    #[doc = "1: Generate EOF when DMA has popped all data from FIFO."]
    OnPop  = 1,
}
impl From<OUT_EOF_MODE> for bool {
    #[inline(always)]
    fn from(variant: OUT_EOF_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<OUT_EOF_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUT_EOF_MODE {
        match self.bits {
            false => OUT_EOF_MODE::OnPush,
            true => OUT_EOF_MODE::OnPop,
        }
    }
    #[doc = "Generate EOF when AHB has pushed all data to FIFO."]
    #[inline(always)]
    pub fn is_on_push(&self) -> bool {
        *self == OUT_EOF_MODE::OnPush
    }
    #[doc = "Generate EOF when DMA has popped all data from FIFO."]
    #[inline(always)]
    pub fn is_on_pop(&self) -> bool {
        *self == OUT_EOF_MODE::OnPop
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, OUT_EOF_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Generate EOF when AHB has pushed all data to FIFO."]
    #[inline(always)]
    pub fn on_push(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::OnPush)
    }
    #[doc = "Generate EOF when DMA has popped all data from FIFO."]
    #[inline(always)]
    pub fn on_pop(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::OnPop)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to reset in DMA FSM."]
    #[inline(always)]
    pub fn in_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to reset out DMA FSM."]
    #[inline(always)]
    pub fn out_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to reset AHB interface cmdFIFO of DMA."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to reset AHB interface of DMA."]
    #[inline(always)]
    pub fn ahbm_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reserved."]
    #[inline(always)]
    pub fn in_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Reserved."]
    #[inline(always)]
    pub fn out_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to enable automatic outlink writeback when all the data in TX FIFO has been transmitted."]
    #[inline(always)]
    pub fn out_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved."]
    #[inline(always)]
    pub fn out_no_restart_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - This register is used to specify the generation mode of UHCI_OUT_EOF_INT interrupt. 1: When DMA has popped all data from FIFO. 0: When AHB has pushed all data to FIFO."]
    #[inline(always)]
    pub fn out_eof_mode(&self) -> crate::BitReader<OUT_EOF_MODE> {
        <crate::BitReader<OUT_EOF_MODE>>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set this bit to link up UHCI and UART0."]
    #[inline(always)]
    pub fn uart0_ce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set this bit to link up UHCI and UART1."]
    #[inline(always)]
    pub fn uart1_ce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - This register is used to specify DMA transmit descriptor transfer mode. 1: burst mode. 0: byte mode."]
    #[inline(always)]
    pub fn outdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - This register is used to specify DMA receive descriptor transfer mode. 1: burst mode. 0: byte mode."]
    #[inline(always)]
    pub fn indscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 15 - 1: UHCI transmitted data would be write back into DMA INFIFO."]
    #[inline(always)]
    pub fn mem_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Set this bit to separate the data frame using a special character."]
    #[inline(always)]
    pub fn seper_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Set this bit to encode the data packet with a formatting header."]
    #[inline(always)]
    pub fn head_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Set this bit to enable UHCI to receive the 16 bit CRC."]
    #[inline(always)]
    pub fn crc_rec_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - If this bit is set to 1, UHCI will end the payload receiving process when UART has been in idle state."]
    #[inline(always)]
    pub fn uart_idle_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - If this bit is set to 1, UHCI decoder stops receiving payload data when the number of received data bytes has reached the specified value. The value is payload length indicated by UCHI packet header when UHCI_HEAD_EN is 1 or the value is a configuration value when UHCI_HEAD_EN is 0. If this bit is set to 0, UHCI decoder stops receiving payload data upon receiving 0xC0."]
    #[inline(always)]
    pub fn len_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set this bit to enable data integrity checking by appending a 16 bit CCITT-CRC to the end of the payload."]
    #[inline(always)]
    pub fn encode_crc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - 1: Force clock on for registers. 0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - If this bit is set to 1, UHCI stops receiving payload data when a NULL frame is received by UART."]
    #[inline(always)]
    pub fn uart_rx_brk_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to reset in DMA FSM."]
    #[inline(always)]
    pub fn in_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset out DMA FSM."]
    #[inline(always)]
    pub fn out_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset AHB interface cmdFIFO of DMA."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to reset AHB interface of DMA."]
    #[inline(always)]
    pub fn ahbm_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Reserved."]
    #[inline(always)]
    pub fn in_loop_test(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Reserved."]
    #[inline(always)]
    pub fn out_loop_test(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to enable automatic outlink writeback when all the data in TX FIFO has been transmitted."]
    #[inline(always)]
    pub fn out_auto_wrback(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved."]
    #[inline(always)]
    pub fn out_no_restart_clr(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - This register is used to specify the generation mode of UHCI_OUT_EOF_INT interrupt. 1: When DMA has popped all data from FIFO. 0: When AHB has pushed all data to FIFO."]
    #[inline(always)]
    pub fn out_eof_mode(&mut self) -> crate::BitWriter<'_, CONF0_SPEC, OUT_EOF_MODE> {
        <crate::BitWriter<'_, CONF0_SPEC, OUT_EOF_MODE>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to link up UHCI and UART0."]
    #[inline(always)]
    pub fn uart0_ce(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to link up UHCI and UART1."]
    #[inline(always)]
    pub fn uart1_ce(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 12 - This register is used to specify DMA transmit descriptor transfer mode. 1: burst mode. 0: byte mode."]
    #[inline(always)]
    pub fn outdscr_burst_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - This register is used to specify DMA receive descriptor transfer mode. 1: burst mode. 0: byte mode."]
    #[inline(always)]
    pub fn indscr_burst_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 15 - 1: UHCI transmitted data would be write back into DMA INFIFO."]
    #[inline(always)]
    pub fn mem_trans_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Set this bit to separate the data frame using a special character."]
    #[inline(always)]
    pub fn seper_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Set this bit to encode the data packet with a formatting header."]
    #[inline(always)]
    pub fn head_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Set this bit to enable UHCI to receive the 16 bit CRC."]
    #[inline(always)]
    pub fn crc_rec_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - If this bit is set to 1, UHCI will end the payload receiving process when UART has been in idle state."]
    #[inline(always)]
    pub fn uart_idle_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - If this bit is set to 1, UHCI decoder stops receiving payload data when the number of received data bytes has reached the specified value. The value is payload length indicated by UCHI packet header when UHCI_HEAD_EN is 1 or the value is a configuration value when UHCI_HEAD_EN is 0. If this bit is set to 0, UHCI decoder stops receiving payload data upon receiving 0xC0."]
    #[inline(always)]
    pub fn len_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Set this bit to enable data integrity checking by appending a 16 bit CCITT-CRC to the end of the payload."]
    #[inline(always)]
    pub fn encode_crc_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - 1: Force clock on for registers. 0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - If this bit is set to 1, UHCI stops receiving payload data when a NULL frame is received by UART."]
    #[inline(always)]
    pub fn uart_rx_brk_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 23)
    }
}
#[doc = "`CONF0` register"]
pub struct CONF0_SPEC;
unsafe impl crate::RegisterSpec for CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0037_0100;
}
