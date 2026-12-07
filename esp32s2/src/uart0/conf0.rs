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
    #[doc = "Bit 0 - This register is used to configure the parity check mode. 0: even. 1: odd."]
    #[inline(always)]
    pub fn parity(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to enable UART parity check."]
    #[inline(always)]
    pub fn parity_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - This register is used to set the length of data. 0: 5 bits. 1: 6 bits. 2: 7 bits. 3: 8 bits."]
    #[inline(always)]
    pub fn bit_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - This register is used to set the length of stop bit. 1: 1 bit. 2: 1.5 bits. 3: 2 bits."]
    #[inline(always)]
    pub fn stop_bit_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - This register is used to configure the software RTS signal which is used in software flow control."]
    #[inline(always)]
    pub fn sw_rts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - This register is used to configure the software DTR signal which is used in software flow control."]
    #[inline(always)]
    pub fn sw_dtr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set this bit to enable the transmitter to send NULL characters when the process of sending data is done."]
    #[inline(always)]
    pub fn txd_brk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set this bit to enable IrDA loopback mode."]
    #[inline(always)]
    pub fn irda_dplx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - This is the start enable bit for IrDA transmitter."]
    #[inline(always)]
    pub fn irda_tx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - 1: The IrDA transmitter's 11th bit is the same as 10th bit. 0: Set IrDA transmitter's 11th bit to 0."]
    #[inline(always)]
    pub fn irda_wctl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to invert the level of IrDA transmitter."]
    #[inline(always)]
    pub fn irda_tx_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to invert the level of IrDA receiver."]
    #[inline(always)]
    pub fn irda_rx_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Set this bit to enable UART loopback test mode."]
    #[inline(always)]
    pub fn loopback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit to enable flow control function for the transmitter."]
    #[inline(always)]
    pub fn tx_flow_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Set this bit to enable IrDA protocol."]
    #[inline(always)]
    pub fn irda_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Set this bit to reset the UART RX FIFO."]
    #[inline(always)]
    pub fn rxfifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Set this bit to reset the UART TX FIFO."]
    #[inline(always)]
    pub fn txfifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Set this bit to invert the level of UART RXD signal."]
    #[inline(always)]
    pub fn rxd_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Set this bit to invert the level of UART CTS signal."]
    #[inline(always)]
    pub fn cts_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set this bit to invert the level of UART DSR signal."]
    #[inline(always)]
    pub fn dsr_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Set this bit to invert the level of UART TXD signal."]
    #[inline(always)]
    pub fn txd_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Set this bit to invert the level of UART RTS signal."]
    #[inline(always)]
    pub fn rts_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Set this bit to invert the level of UART DTR signal."]
    #[inline(always)]
    pub fn dtr_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: Force clock on for registers. 0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - 1: The receiver stops storing data into FIFO when data is wrong. 0: The receiver stores the data even if the received data is wrong."]
    #[inline(always)]
    pub fn err_wr_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - This register is used to select the clock. 1: APB_CLK. 0: REF_TICK."]
    #[inline(always)]
    pub fn tick_ref_always_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - The signal to enable UART RAM clock gating. 1: UART RAM powers on, the data of which can be read and written. 0: UART RAM powers down."]
    #[inline(always)]
    pub fn mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This register is used to configure the parity check mode. 0: even. 1: odd."]
    #[inline(always)]
    pub fn parity(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to enable UART parity check."]
    #[inline(always)]
    pub fn parity_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - This register is used to set the length of data. 0: 5 bits. 1: 6 bits. 2: 7 bits. 3: 8 bits."]
    #[inline(always)]
    pub fn bit_num(&mut self) -> crate::FieldWriter<'_, CONF0_SPEC, 2> {
        <crate::FieldWriter<'_, CONF0_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - This register is used to set the length of stop bit. 1: 1 bit. 2: 1.5 bits. 3: 2 bits."]
    #[inline(always)]
    pub fn stop_bit_num(&mut self) -> crate::FieldWriter<'_, CONF0_SPEC, 2> {
        <crate::FieldWriter<'_, CONF0_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 6 - This register is used to configure the software RTS signal which is used in software flow control."]
    #[inline(always)]
    pub fn sw_rts(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - This register is used to configure the software DTR signal which is used in software flow control."]
    #[inline(always)]
    pub fn sw_dtr(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to enable the transmitter to send NULL characters when the process of sending data is done."]
    #[inline(always)]
    pub fn txd_brk(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to enable IrDA loopback mode."]
    #[inline(always)]
    pub fn irda_dplx(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - This is the start enable bit for IrDA transmitter."]
    #[inline(always)]
    pub fn irda_tx_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - 1: The IrDA transmitter's 11th bit is the same as 10th bit. 0: Set IrDA transmitter's 11th bit to 0."]
    #[inline(always)]
    pub fn irda_wctl(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to invert the level of IrDA transmitter."]
    #[inline(always)]
    pub fn irda_tx_inv(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to invert the level of IrDA receiver."]
    #[inline(always)]
    pub fn irda_rx_inv(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Set this bit to enable UART loopback test mode."]
    #[inline(always)]
    pub fn loopback(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set this bit to enable flow control function for the transmitter."]
    #[inline(always)]
    pub fn tx_flow_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Set this bit to enable IrDA protocol."]
    #[inline(always)]
    pub fn irda_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Set this bit to reset the UART RX FIFO."]
    #[inline(always)]
    pub fn rxfifo_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Set this bit to reset the UART TX FIFO."]
    #[inline(always)]
    pub fn txfifo_rst(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Set this bit to invert the level of UART RXD signal."]
    #[inline(always)]
    pub fn rxd_inv(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Set this bit to invert the level of UART CTS signal."]
    #[inline(always)]
    pub fn cts_inv(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Set this bit to invert the level of UART DSR signal."]
    #[inline(always)]
    pub fn dsr_inv(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Set this bit to invert the level of UART TXD signal."]
    #[inline(always)]
    pub fn txd_inv(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Set this bit to invert the level of UART RTS signal."]
    #[inline(always)]
    pub fn rts_inv(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Set this bit to invert the level of UART DTR signal."]
    #[inline(always)]
    pub fn dtr_inv(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: Force clock on for registers. 0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - 1: The receiver stops storing data into FIFO when data is wrong. 0: The receiver stores the data even if the received data is wrong."]
    #[inline(always)]
    pub fn err_wr_mask(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - This register is used to select the clock. 1: APB_CLK. 0: REF_TICK."]
    #[inline(always)]
    pub fn tick_ref_always_on(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - The signal to enable UART RAM clock gating. 1: UART RAM powers on, the data of which can be read and written. 0: UART RAM powers down."]
    #[inline(always)]
    pub fn mem_clk_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 28)
    }
}
#[doc = "`CONF0` register"]
pub struct CONF0_SPEC;
unsafe impl crate::RegisterSpec for CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1800_001c;
}
