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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to reset in link operations."]
    #[inline(always)]
    pub fn in_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to reset out link operations."]
    #[inline(always)]
    pub fn out_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to reset dma ahb fifo."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to reset dma ahb interface."]
    #[inline(always)]
    pub fn ahbm_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to enable loop test for in links."]
    #[inline(always)]
    pub fn in_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to enable loop test for out links."]
    #[inline(always)]
    pub fn out_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - when in link's length is 0 go on to use the next in link automatically."]
    #[inline(always)]
    pub fn out_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - don't use"]
    #[inline(always)]
    pub fn out_no_restart_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set this bit to produce eof after DMA pops all data clear this bit to produce eof after DMA pushes all data"]
    #[inline(always)]
    pub fn out_eof_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set this bit to use UART to transmit or receive data."]
    #[inline(always)]
    pub fn uart0_ce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set this bit to use UART1 to transmit or receive data."]
    #[inline(always)]
    pub fn uart1_ce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set this bit to use UART2 to transmit or receive data."]
    #[inline(always)]
    pub fn uart2_ce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to enable DMA in links to use burst mode."]
    #[inline(always)]
    pub fn outdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to enable DMA out links to use burst mode."]
    #[inline(always)]
    pub fn indscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Set this bit to enable DMA burst MODE"]
    #[inline(always)]
    pub fn out_data_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn mem_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Set this bit to use special char to separate the data frame."]
    #[inline(always)]
    pub fn seper_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Set this bit to enable to use head packet before the data frame."]
    #[inline(always)]
    pub fn head_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Set this bit to enable receiver''s ability of crc calculation when crc_en bit in head packet is 1 then there will be crc bytes after data_frame"]
    #[inline(always)]
    pub fn crc_rec_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Set this bit to enable to use idle time when the idle time after data frame is satisfied this means the end of a data frame."]
    #[inline(always)]
    pub fn uart_idle_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Set this bit to enable to use packet_len in packet head when the received data is equal to packet_len this means the end of a data frame."]
    #[inline(always)]
    pub fn len_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set this bit to enable crc calculation for data frame when bit6 in the head packet is 1."]
    #[inline(always)]
    pub fn encode_crc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Set this bit to enable clock-gating for read or write registers."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Set this bit to enable to use brk char as the end of a data frame."]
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
    #[doc = "Bit 0 - Set this bit to reset in link operations."]
    #[inline(always)]
    pub fn in_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset out link operations."]
    #[inline(always)]
    pub fn out_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset dma ahb fifo."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to reset dma ahb interface."]
    #[inline(always)]
    pub fn ahbm_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to enable loop test for in links."]
    #[inline(always)]
    pub fn in_loop_test(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to enable loop test for out links."]
    #[inline(always)]
    pub fn out_loop_test(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - when in link's length is 0 go on to use the next in link automatically."]
    #[inline(always)]
    pub fn out_auto_wrback(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - don't use"]
    #[inline(always)]
    pub fn out_no_restart_clr(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to produce eof after DMA pops all data clear this bit to produce eof after DMA pushes all data"]
    #[inline(always)]
    pub fn out_eof_mode(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to use UART to transmit or receive data."]
    #[inline(always)]
    pub fn uart0_ce(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to use UART1 to transmit or receive data."]
    #[inline(always)]
    pub fn uart1_ce(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to use UART2 to transmit or receive data."]
    #[inline(always)]
    pub fn uart2_ce(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to enable DMA in links to use burst mode."]
    #[inline(always)]
    pub fn outdscr_burst_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to enable DMA out links to use burst mode."]
    #[inline(always)]
    pub fn indscr_burst_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Set this bit to enable DMA burst MODE"]
    #[inline(always)]
    pub fn out_data_burst_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn mem_trans_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Set this bit to use special char to separate the data frame."]
    #[inline(always)]
    pub fn seper_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Set this bit to enable to use head packet before the data frame."]
    #[inline(always)]
    pub fn head_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Set this bit to enable receiver''s ability of crc calculation when crc_en bit in head packet is 1 then there will be crc bytes after data_frame"]
    #[inline(always)]
    pub fn crc_rec_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Set this bit to enable to use idle time when the idle time after data frame is satisfied this means the end of a data frame."]
    #[inline(always)]
    pub fn uart_idle_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Set this bit to enable to use packet_len in packet head when the received data is equal to packet_len this means the end of a data frame."]
    #[inline(always)]
    pub fn len_eof_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Set this bit to enable crc calculation for data frame when bit6 in the head packet is 1."]
    #[inline(always)]
    pub fn encode_crc_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Set this bit to enable clock-gating for read or write registers."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Set this bit to enable to use brk char as the end of a data frame."]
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
