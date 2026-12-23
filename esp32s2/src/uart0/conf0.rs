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
#[doc = "This register is used to configure the parity check mode. 0: even. 1: odd.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PARITY {
    #[doc = "0: Even parity."]
    Even = 0,
    #[doc = "1: Odd parity."]
    Odd  = 1,
}
impl From<PARITY> for bool {
    #[inline(always)]
    fn from(variant: PARITY) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PARITY> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PARITY {
        match self.bits {
            false => PARITY::Even,
            true => PARITY::Odd,
        }
    }
    #[doc = "Even parity."]
    #[inline(always)]
    pub fn is_even(&self) -> bool {
        *self == PARITY::Even
    }
    #[doc = "Odd parity."]
    #[inline(always)]
    pub fn is_odd(&self) -> bool {
        *self == PARITY::Odd
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PARITY>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Even parity."]
    #[inline(always)]
    pub fn even(self) -> &'a mut REG::W {
        self.variant(PARITY::Even)
    }
    #[doc = "Odd parity."]
    #[inline(always)]
    pub fn odd(self) -> &'a mut REG::W {
        self.variant(PARITY::Odd)
    }
}
#[doc = "This register is used to set the length of data. 0: 5 bits. 1: 6 bits. 2: 7 bits. 3: 8 bits.\n\nValue on reset: 3"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BIT_NUM {
    #[doc = "0: 5 data bits."]
    Bits5 = 0,
    #[doc = "1: 6 data bits."]
    Bits6 = 1,
    #[doc = "2: 7 data bits."]
    Bits7 = 2,
    #[doc = "3: 8 data bits."]
    Bits8 = 3,
}
impl From<BIT_NUM> for u8 {
    #[inline(always)]
    fn from(variant: BIT_NUM) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BIT_NUM {
    type Ux = u8;
}
impl crate::IsEnum for BIT_NUM {}
impl crate::FieldReader<BIT_NUM> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BIT_NUM {
        match self.bits {
            0 => BIT_NUM::Bits5,
            1 => BIT_NUM::Bits6,
            2 => BIT_NUM::Bits7,
            3 => BIT_NUM::Bits8,
            _ => unreachable!(),
        }
    }
    #[doc = "5 data bits."]
    #[inline(always)]
    pub fn is_bits5(&self) -> bool {
        *self == BIT_NUM::Bits5
    }
    #[doc = "6 data bits."]
    #[inline(always)]
    pub fn is_bits6(&self) -> bool {
        *self == BIT_NUM::Bits6
    }
    #[doc = "7 data bits."]
    #[inline(always)]
    pub fn is_bits7(&self) -> bool {
        *self == BIT_NUM::Bits7
    }
    #[doc = "8 data bits."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == BIT_NUM::Bits8
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, BIT_NUM, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "5 data bits."]
    #[inline(always)]
    pub fn bits5(self) -> &'a mut REG::W {
        self.variant(BIT_NUM::Bits5)
    }
    #[doc = "6 data bits."]
    #[inline(always)]
    pub fn bits6(self) -> &'a mut REG::W {
        self.variant(BIT_NUM::Bits6)
    }
    #[doc = "7 data bits."]
    #[inline(always)]
    pub fn bits7(self) -> &'a mut REG::W {
        self.variant(BIT_NUM::Bits7)
    }
    #[doc = "8 data bits."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut REG::W {
        self.variant(BIT_NUM::Bits8)
    }
}
#[doc = "This register is used to set the length of stop bit. 1: 1 bit. 2: 1.5 bits. 3: 2 bits.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum STOP_BIT_NUM {
    #[doc = "1: 1 stop bit."]
    Bits1   = 1,
    #[doc = "2: 1.5 stop bits."]
    Bits1_5 = 2,
    #[doc = "3: 2 stop bits."]
    Bits2   = 3,
}
impl From<STOP_BIT_NUM> for u8 {
    #[inline(always)]
    fn from(variant: STOP_BIT_NUM) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for STOP_BIT_NUM {
    type Ux = u8;
}
impl crate::IsEnum for STOP_BIT_NUM {}
impl crate::FieldReader<STOP_BIT_NUM> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<STOP_BIT_NUM> {
        match self.bits {
            1 => Some(STOP_BIT_NUM::Bits1),
            2 => Some(STOP_BIT_NUM::Bits1_5),
            3 => Some(STOP_BIT_NUM::Bits2),
            _ => None,
        }
    }
    #[doc = "1 stop bit."]
    #[inline(always)]
    pub fn is_bits1(&self) -> bool {
        *self == STOP_BIT_NUM::Bits1
    }
    #[doc = "1.5 stop bits."]
    #[inline(always)]
    pub fn is_bits1_5(&self) -> bool {
        *self == STOP_BIT_NUM::Bits1_5
    }
    #[doc = "2 stop bits."]
    #[inline(always)]
    pub fn is_bits2(&self) -> bool {
        *self == STOP_BIT_NUM::Bits2
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, STOP_BIT_NUM>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "1 stop bit."]
    #[inline(always)]
    pub fn bits1(self) -> &'a mut REG::W {
        self.variant(STOP_BIT_NUM::Bits1)
    }
    #[doc = "1.5 stop bits."]
    #[inline(always)]
    pub fn bits1_5(self) -> &'a mut REG::W {
        self.variant(STOP_BIT_NUM::Bits1_5)
    }
    #[doc = "2 stop bits."]
    #[inline(always)]
    pub fn bits2(self) -> &'a mut REG::W {
        self.variant(STOP_BIT_NUM::Bits2)
    }
}
#[doc = "This register is used to select the clock. 1: APB_CLK. 0: REF_TICK.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TICK_REF_ALWAYS_ON {
    #[doc = "0: REF_TICK."]
    RefTick = 0,
    #[doc = "1: APB_CLK."]
    Apb     = 1,
}
impl From<TICK_REF_ALWAYS_ON> for bool {
    #[inline(always)]
    fn from(variant: TICK_REF_ALWAYS_ON) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TICK_REF_ALWAYS_ON> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TICK_REF_ALWAYS_ON {
        match self.bits {
            false => TICK_REF_ALWAYS_ON::RefTick,
            true => TICK_REF_ALWAYS_ON::Apb,
        }
    }
    #[doc = "REF_TICK."]
    #[inline(always)]
    pub fn is_ref_tick(&self) -> bool {
        *self == TICK_REF_ALWAYS_ON::RefTick
    }
    #[doc = "APB_CLK."]
    #[inline(always)]
    pub fn is_apb(&self) -> bool {
        *self == TICK_REF_ALWAYS_ON::Apb
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TICK_REF_ALWAYS_ON>
where
    REG: crate::RegisterSpec,
{
    #[doc = "REF_TICK."]
    #[inline(always)]
    pub fn ref_tick(self) -> &'a mut REG::W {
        self.variant(TICK_REF_ALWAYS_ON::RefTick)
    }
    #[doc = "APB_CLK."]
    #[inline(always)]
    pub fn apb(self) -> &'a mut REG::W {
        self.variant(TICK_REF_ALWAYS_ON::Apb)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - This register is used to configure the parity check mode. 0: even. 1: odd."]
    #[inline(always)]
    pub fn parity(&self) -> crate::BitReader<PARITY> {
        <crate::BitReader<PARITY>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to enable UART parity check."]
    #[inline(always)]
    pub fn parity_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - This register is used to set the length of data. 0: 5 bits. 1: 6 bits. 2: 7 bits. 3: 8 bits."]
    #[inline(always)]
    pub fn bit_num(&self) -> crate::FieldReader<BIT_NUM> {
        <crate::FieldReader<BIT_NUM>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - This register is used to set the length of stop bit. 1: 1 bit. 2: 1.5 bits. 3: 2 bits."]
    #[inline(always)]
    pub fn stop_bit_num(&self) -> crate::FieldReader<STOP_BIT_NUM> {
        <crate::FieldReader<STOP_BIT_NUM>>::new(((self.bits >> 4) & 3) as u8)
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
    pub fn tick_ref_always_on(&self) -> crate::BitReader<TICK_REF_ALWAYS_ON> {
        <crate::BitReader<TICK_REF_ALWAYS_ON>>::new(((self.bits >> 27) & 1) != 0)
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
    pub fn parity(&mut self) -> crate::BitWriter<'_, CONF0_SPEC, PARITY> {
        <crate::BitWriter<'_, CONF0_SPEC, PARITY>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to enable UART parity check."]
    #[inline(always)]
    pub fn parity_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - This register is used to set the length of data. 0: 5 bits. 1: 6 bits. 2: 7 bits. 3: 8 bits."]
    #[inline(always)]
    pub fn bit_num(&mut self) -> crate::FieldWriter<'_, CONF0_SPEC, 2, BIT_NUM, crate::Safe> {
        <crate::FieldWriter<'_, CONF0_SPEC, 2, BIT_NUM, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - This register is used to set the length of stop bit. 1: 1 bit. 2: 1.5 bits. 3: 2 bits."]
    #[inline(always)]
    pub fn stop_bit_num(&mut self) -> crate::FieldWriter<'_, CONF0_SPEC, 2, STOP_BIT_NUM> {
        <crate::FieldWriter<'_, CONF0_SPEC, 2, STOP_BIT_NUM>>::new(self, 4)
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
    pub fn tick_ref_always_on(&mut self) -> crate::BitWriter<'_, CONF0_SPEC, TICK_REF_ALWAYS_ON> {
        <crate::BitWriter<'_, CONF0_SPEC, TICK_REF_ALWAYS_ON>>::new(self, 27)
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
