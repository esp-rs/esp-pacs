#[doc = "Register `TX_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set this bit to enable slave transmitter mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TX_SLAVE_MOD {
    #[doc = "0: Master mode."]
    Master = 0,
    #[doc = "1: Slave mode."]
    Slave  = 1,
}
impl From<TX_SLAVE_MOD> for bool {
    #[inline(always)]
    fn from(variant: TX_SLAVE_MOD) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TX_SLAVE_MOD> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TX_SLAVE_MOD {
        match self.bits {
            false => TX_SLAVE_MOD::Master,
            true => TX_SLAVE_MOD::Slave,
        }
    }
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn is_master(&self) -> bool {
        *self == TX_SLAVE_MOD::Master
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn is_slave(&self) -> bool {
        *self == TX_SLAVE_MOD::Slave
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TX_SLAVE_MOD>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn master(self) -> &'a mut REG::W {
        self.variant(TX_SLAVE_MOD::Master)
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn slave(self) -> &'a mut REG::W {
        self.variant(TX_SLAVE_MOD::Slave)
    }
}
#[doc = "I2S Tx bit endian. 1:small endian, the LSB is sent first. 0:big endian, the MSB is sent first.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TX_BIT_ORDER {
    #[doc = "0: MSB transmitted first."]
    MsbFirst = 0,
    #[doc = "1: LSB transmitted first."]
    LsbFirst = 1,
}
impl From<TX_BIT_ORDER> for bool {
    #[inline(always)]
    fn from(variant: TX_BIT_ORDER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TX_BIT_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TX_BIT_ORDER {
        match self.bits {
            false => TX_BIT_ORDER::MsbFirst,
            true => TX_BIT_ORDER::LsbFirst,
        }
    }
    #[doc = "MSB transmitted first."]
    #[inline(always)]
    pub fn is_msb_first(&self) -> bool {
        *self == TX_BIT_ORDER::MsbFirst
    }
    #[doc = "LSB transmitted first."]
    #[inline(always)]
    pub fn is_lsb_first(&self) -> bool {
        *self == TX_BIT_ORDER::LsbFirst
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TX_BIT_ORDER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "MSB transmitted first."]
    #[inline(always)]
    pub fn msb_first(self) -> &'a mut REG::W {
        self.variant(TX_BIT_ORDER::MsbFirst)
    }
    #[doc = "LSB transmitted first."]
    #[inline(always)]
    pub fn lsb_first(self) -> &'a mut REG::W {
        self.variant(TX_BIT_ORDER::LsbFirst)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 2 - Set this bit to start transmitting data"]
    #[inline(always)]
    pub fn tx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to enable slave transmitter mode"]
    #[inline(always)]
    pub fn tx_slave_mod(&self) -> crate::BitReader<TX_SLAVE_MOD> {
        <crate::BitReader<TX_SLAVE_MOD>>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to stop disable output BCK signal and WS signal when tx FIFO is emtpy"]
    #[inline(always)]
    pub fn tx_stop_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - 1: The value of Left channel data is equal to the value of right channel data in I2S TX mono mode or TDM channel select mode. 0: The invalid channel data is reg_i2s_single_data in I2S TX mono mode or TDM channel select mode."]
    #[inline(always)]
    pub fn tx_chan_equal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to enable transmitter in mono mode"]
    #[inline(always)]
    pub fn tx_mono(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - I2S Tx byte endian, 1: low addr value to high addr. 0: low addr with low addr value."]
    #[inline(always)]
    pub fn tx_big_endian(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set 1 to update I2S TX registers from APB clock domain to I2S TX clock domain. This bit will be cleared by hardware after update register done."]
    #[inline(always)]
    pub fn tx_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - 1: The first channel data value is valid in I2S TX mono mode. 0: The second channel data value is valid in I2S TX mono mode."]
    #[inline(always)]
    pub fn tx_mono_fst_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - I2S TX compress/decompress configuration bit. & 0 (atol): A-Law decompress, 1 (ltoa) : A-Law compress, 2 (utol) : u-Law decompress, 3 (ltou) : u-Law compress. &"]
    #[inline(always)]
    pub fn tx_pcm_conf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bit 12 - Set this bit to bypass Compress/Decompress module for transmitted data."]
    #[inline(always)]
    pub fn tx_pcm_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to enable transmitter in Phillips standard mode"]
    #[inline(always)]
    pub fn tx_msb_shift(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - 1: BCK is not delayed to generate pos/neg edge in master mode. 0: BCK is delayed to generate pos/neg edge in master mode."]
    #[inline(always)]
    pub fn tx_bck_no_dly(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - 1: I2S TX left alignment mode. 0: I2S TX right alignment mode."]
    #[inline(always)]
    pub fn tx_left_align(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - 1: Sent 32 bits in 24 channel bits mode. 0: Sent 24 bits in 24 channel bits mode"]
    #[inline(always)]
    pub fn tx_24_fill_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - 0: WS should be 0 when sending left channel data, and WS is 1in right channel. 1: WS should be 1 when sending left channel data, and WS is 0in right channel."]
    #[inline(always)]
    pub fn tx_ws_idle_pol(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - I2S Tx bit endian. 1:small endian, the LSB is sent first. 0:big endian, the MSB is sent first."]
    #[inline(always)]
    pub fn tx_bit_order(&self) -> crate::BitReader<TX_BIT_ORDER> {
        <crate::BitReader<TX_BIT_ORDER>>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - 1: Enable I2S TDM Tx mode . 0: Disable."]
    #[inline(always)]
    pub fn tx_tdm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - 1: Enable I2S PDM Tx mode . 0: Disable."]
    #[inline(always)]
    pub fn tx_pdm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:26 - Bit clock configuration bits in transmitter mode."]
    #[inline(always)]
    pub fn tx_bck_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x3f) as u8)
    }
    #[doc = "Bits 27:29 - I2S transmitter channel mode configuration bits."]
    #[inline(always)]
    pub fn tx_chan_mod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bit 30 - Enable signal loop back mode with transmitter module and receiver module sharing the same WS and BCK signals."]
    #[inline(always)]
    pub fn sig_loopback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to reset transmitter"]
    #[inline(always)]
    pub fn tx_reset(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset Tx AFIFO"]
    #[inline(always)]
    pub fn tx_fifo_reset(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to start transmitting data"]
    #[inline(always)]
    pub fn tx_start(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to enable slave transmitter mode"]
    #[inline(always)]
    pub fn tx_slave_mod(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC, TX_SLAVE_MOD> {
        <crate::BitWriter<'_, TX_CONF_SPEC, TX_SLAVE_MOD>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to stop disable output BCK signal and WS signal when tx FIFO is emtpy"]
    #[inline(always)]
    pub fn tx_stop_en(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - 1: The value of Left channel data is equal to the value of right channel data in I2S TX mono mode or TDM channel select mode. 0: The invalid channel data is reg_i2s_single_data in I2S TX mono mode or TDM channel select mode."]
    #[inline(always)]
    pub fn tx_chan_equal(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to enable transmitter in mono mode"]
    #[inline(always)]
    pub fn tx_mono(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - I2S Tx byte endian, 1: low addr value to high addr. 0: low addr with low addr value."]
    #[inline(always)]
    pub fn tx_big_endian(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set 1 to update I2S TX registers from APB clock domain to I2S TX clock domain. This bit will be cleared by hardware after update register done."]
    #[inline(always)]
    pub fn tx_update(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - 1: The first channel data value is valid in I2S TX mono mode. 0: The second channel data value is valid in I2S TX mono mode."]
    #[inline(always)]
    pub fn tx_mono_fst_vld(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:11 - I2S TX compress/decompress configuration bit. & 0 (atol): A-Law decompress, 1 (ltoa) : A-Law compress, 2 (utol) : u-Law decompress, 3 (ltou) : u-Law compress. &"]
    #[inline(always)]
    pub fn tx_pcm_conf(&mut self) -> crate::FieldWriter<'_, TX_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, TX_CONF_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bit 12 - Set this bit to bypass Compress/Decompress module for transmitted data."]
    #[inline(always)]
    pub fn tx_pcm_bypass(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to enable transmitter in Phillips standard mode"]
    #[inline(always)]
    pub fn tx_msb_shift(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - 1: BCK is not delayed to generate pos/neg edge in master mode. 0: BCK is delayed to generate pos/neg edge in master mode."]
    #[inline(always)]
    pub fn tx_bck_no_dly(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - 1: I2S TX left alignment mode. 0: I2S TX right alignment mode."]
    #[inline(always)]
    pub fn tx_left_align(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 1: Sent 32 bits in 24 channel bits mode. 0: Sent 24 bits in 24 channel bits mode"]
    #[inline(always)]
    pub fn tx_24_fill_en(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - 0: WS should be 0 when sending left channel data, and WS is 1in right channel. 1: WS should be 1 when sending left channel data, and WS is 0in right channel."]
    #[inline(always)]
    pub fn tx_ws_idle_pol(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - I2S Tx bit endian. 1:small endian, the LSB is sent first. 0:big endian, the MSB is sent first."]
    #[inline(always)]
    pub fn tx_bit_order(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC, TX_BIT_ORDER> {
        <crate::BitWriter<'_, TX_CONF_SPEC, TX_BIT_ORDER>>::new(self, 18)
    }
    #[doc = "Bit 19 - 1: Enable I2S TDM Tx mode . 0: Disable."]
    #[inline(always)]
    pub fn tx_tdm_en(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - 1: Enable I2S PDM Tx mode . 0: Disable."]
    #[inline(always)]
    pub fn tx_pdm_en(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bits 21:26 - Bit clock configuration bits in transmitter mode."]
    #[inline(always)]
    pub fn tx_bck_div_num(&mut self) -> crate::FieldWriter<'_, TX_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, TX_CONF_SPEC, 6>>::new(self, 21)
    }
    #[doc = "Bits 27:29 - I2S transmitter channel mode configuration bits."]
    #[inline(always)]
    pub fn tx_chan_mod(&mut self) -> crate::FieldWriter<'_, TX_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, TX_CONF_SPEC, 3>>::new(self, 27)
    }
    #[doc = "Bit 30 - Enable signal loop back mode with transmitter module and receiver module sharing the same WS and BCK signals."]
    #[inline(always)]
    pub fn sig_loopback(&mut self) -> crate::BitWriter<'_, TX_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CONF_SPEC>>::new(self, 30)
    }
}
#[doc = "`TX_CONF` register"]
pub struct TX_CONF_SPEC;
unsafe impl crate::RegisterSpec for TX_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00c0_f210;
}
