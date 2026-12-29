#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set this bit to enable slave transmitter mode.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SLAVE_MODE {
    #[doc = "0: Master mode."]
    Master = 0,
    #[doc = "1: Slave mode."]
    Slave  = 1,
}
impl From<SLAVE_MODE> for bool {
    #[inline(always)]
    fn from(variant: SLAVE_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SLAVE_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SLAVE_MODE {
        match self.bits {
            false => SLAVE_MODE::Master,
            true => SLAVE_MODE::Slave,
        }
    }
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn is_master(&self) -> bool {
        *self == SLAVE_MODE::Master
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn is_slave(&self) -> bool {
        *self == SLAVE_MODE::Slave
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SLAVE_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn master(self) -> &'a mut REG::W {
        self.variant(SLAVE_MODE::Master)
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn slave(self) -> &'a mut REG::W {
        self.variant(SLAVE_MODE::Slave)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 4 - Set this bit to start transmitting data."]
    #[inline(always)]
    pub fn tx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to start receiving data."]
    #[inline(always)]
    pub fn rx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to enable slave transmitter mode."]
    #[inline(always)]
    pub fn tx_slave_mod(&self) -> crate::BitReader<SLAVE_MODE> {
        <crate::BitReader<SLAVE_MODE>>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to enable slave receiver mode."]
    #[inline(always)]
    pub fn rx_slave_mod(&self) -> crate::BitReader<SLAVE_MODE> {
        <crate::BitReader<SLAVE_MODE>>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set this bit to transmit right channel data first."]
    #[inline(always)]
    pub fn tx_right_first(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set this bit to receive right channel data first."]
    #[inline(always)]
    pub fn rx_right_first(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set this bit to enable transmitter in Phillips standard mode."]
    #[inline(always)]
    pub fn tx_msb_shift(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set this bit to enable receiver in Phillips standard mode."]
    #[inline(always)]
    pub fn rx_msb_shift(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to enable transmitter in PCM standard mode."]
    #[inline(always)]
    pub fn tx_short_sync(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to enable receiver in PCM standard mode."]
    #[inline(always)]
    pub fn rx_short_sync(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Set this bit to enable transmitter in mono mode."]
    #[inline(always)]
    pub fn tx_mono(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit to enable receiver in mono mode."]
    #[inline(always)]
    pub fn rx_mono(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Set this bit to place right channel data at the MSB in TX FIFO."]
    #[inline(always)]
    pub fn tx_msb_right(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Set this bit to place right channel data at the MSB in RX FIFO."]
    #[inline(always)]
    pub fn rx_msb_right(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - 1:the data in DMA/APB transform from low bits. 0:the data from DMA/APB transform from high bits."]
    #[inline(always)]
    pub fn tx_lsb_first_dma(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - 1:the data in DMA/APB transform from low bits. 0:the data from DMA/APB transform from high bits."]
    #[inline(always)]
    pub fn rx_lsb_first_dma(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Enable signal loopback mode with transmitter module and receiver module sharing the same WS and BCK signals."]
    #[inline(always)]
    pub fn sig_loopback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - I2S TX FIFO reset status. 1: I2S_TX_FIFO_RESET is not completed. 0: I2S_TX_FIFO_RESET is completed."]
    #[inline(always)]
    pub fn tx_fifo_reset_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - I2S RX FIFO reset status. 1: I2S_RX_FIFO_RESET is not completed. 0: I2S_RX_FIFO_RESET is completed."]
    #[inline(always)]
    pub fn rx_fifo_reset_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - I2S TX reset status. 1: I2S_TX_RESET is not completed. 0: I2S_TX_RESET is completed."]
    #[inline(always)]
    pub fn tx_reset_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - 1: Data in left channel is equal to data in right channel. 0: Data in left channel is not equal to data in right channel."]
    #[inline(always)]
    pub fn tx_dma_equal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: Data in left channel is equal to data in right channel. 0: Data in left channel is not equal to data in right channel."]
    #[inline(always)]
    pub fn rx_dma_equal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Set this bit to enable I2S to prepare data earlier."]
    #[inline(always)]
    pub fn pre_req_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - I2S TX byte endianness."]
    #[inline(always)]
    pub fn tx_big_endian(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - I2S RX byte endianness."]
    #[inline(always)]
    pub fn rx_big_endian(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - I2S RX reset status. 1: I2S_RX_RESET is not completed. 0: I2S_RX_RESET is completed."]
    #[inline(always)]
    pub fn rx_reset_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to reset transmitter."]
    #[inline(always)]
    pub fn tx_reset(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset receiver."]
    #[inline(always)]
    pub fn rx_reset(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset TX FIFO."]
    #[inline(always)]
    pub fn tx_fifo_reset(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to reset RX FIFO."]
    #[inline(always)]
    pub fn rx_fifo_reset(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to start transmitting data."]
    #[inline(always)]
    pub fn tx_start(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to start receiving data."]
    #[inline(always)]
    pub fn rx_start(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to enable slave transmitter mode."]
    #[inline(always)]
    pub fn tx_slave_mod(&mut self) -> crate::BitWriter<'_, CONF_SPEC, SLAVE_MODE> {
        <crate::BitWriter<'_, CONF_SPEC, SLAVE_MODE>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to enable slave receiver mode."]
    #[inline(always)]
    pub fn rx_slave_mod(&mut self) -> crate::BitWriter<'_, CONF_SPEC, SLAVE_MODE> {
        <crate::BitWriter<'_, CONF_SPEC, SLAVE_MODE>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to transmit right channel data first."]
    #[inline(always)]
    pub fn tx_right_first(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to receive right channel data first."]
    #[inline(always)]
    pub fn rx_right_first(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to enable transmitter in Phillips standard mode."]
    #[inline(always)]
    pub fn tx_msb_shift(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to enable receiver in Phillips standard mode."]
    #[inline(always)]
    pub fn rx_msb_shift(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to enable transmitter in PCM standard mode."]
    #[inline(always)]
    pub fn tx_short_sync(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to enable receiver in PCM standard mode."]
    #[inline(always)]
    pub fn rx_short_sync(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Set this bit to enable transmitter in mono mode."]
    #[inline(always)]
    pub fn tx_mono(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set this bit to enable receiver in mono mode."]
    #[inline(always)]
    pub fn rx_mono(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Set this bit to place right channel data at the MSB in TX FIFO."]
    #[inline(always)]
    pub fn tx_msb_right(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Set this bit to place right channel data at the MSB in RX FIFO."]
    #[inline(always)]
    pub fn rx_msb_right(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - 1:the data in DMA/APB transform from low bits. 0:the data from DMA/APB transform from high bits."]
    #[inline(always)]
    pub fn tx_lsb_first_dma(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - 1:the data in DMA/APB transform from low bits. 0:the data from DMA/APB transform from high bits."]
    #[inline(always)]
    pub fn rx_lsb_first_dma(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Enable signal loopback mode with transmitter module and receiver module sharing the same WS and BCK signals."]
    #[inline(always)]
    pub fn sig_loopback(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 24 - 1: Data in left channel is equal to data in right channel. 0: Data in left channel is not equal to data in right channel."]
    #[inline(always)]
    pub fn tx_dma_equal(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: Data in left channel is equal to data in right channel. 0: Data in left channel is not equal to data in right channel."]
    #[inline(always)]
    pub fn rx_dma_equal(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Set this bit to enable I2S to prepare data earlier."]
    #[inline(always)]
    pub fn pre_req_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - I2S TX byte endianness."]
    #[inline(always)]
    pub fn tx_big_endian(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - I2S RX byte endianness."]
    #[inline(always)]
    pub fn rx_big_endian(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 28)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x000c_0300;
}
