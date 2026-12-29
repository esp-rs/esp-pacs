#[doc = "Register `RX_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set this bit to enable slave receiver mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RX_SLAVE_MOD {
    #[doc = "0: Master mode."]
    Master = 0,
    #[doc = "1: Slave mode."]
    Slave  = 1,
}
impl From<RX_SLAVE_MOD> for bool {
    #[inline(always)]
    fn from(variant: RX_SLAVE_MOD) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RX_SLAVE_MOD> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_SLAVE_MOD {
        match self.bits {
            false => RX_SLAVE_MOD::Master,
            true => RX_SLAVE_MOD::Slave,
        }
    }
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn is_master(&self) -> bool {
        *self == RX_SLAVE_MOD::Master
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn is_slave(&self) -> bool {
        *self == RX_SLAVE_MOD::Slave
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RX_SLAVE_MOD>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn master(self) -> &'a mut REG::W {
        self.variant(RX_SLAVE_MOD::Master)
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn slave(self) -> &'a mut REG::W {
        self.variant(RX_SLAVE_MOD::Slave)
    }
}
#[doc = "0 : I2S Rx only stop when reg_rx_start is cleared. 1: Stop when reg_rx_start is 0 or in_suc_eof is 1. 2: Stop I2S RX when reg_rx_start is 0 or RX FIFO is full.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_STOP_MODE {
    #[doc = "0: Stop when RX_START is cleared."]
    ClearStart           = 0,
    #[doc = "1: Stop when RX_START is cleared or on in_suc_eof."]
    EofOrClearStart      = 1,
    #[doc = "2: Stop when RX_START is cleared or when RX FIFO is full."]
    FifoFullOrClearStart = 2,
}
impl From<RX_STOP_MODE> for u8 {
    #[inline(always)]
    fn from(variant: RX_STOP_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RX_STOP_MODE {
    type Ux = u8;
}
impl crate::IsEnum for RX_STOP_MODE {}
impl crate::FieldReader<RX_STOP_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RX_STOP_MODE> {
        match self.bits {
            0 => Some(RX_STOP_MODE::ClearStart),
            1 => Some(RX_STOP_MODE::EofOrClearStart),
            2 => Some(RX_STOP_MODE::FifoFullOrClearStart),
            _ => None,
        }
    }
    #[doc = "Stop when RX_START is cleared."]
    #[inline(always)]
    pub fn is_clear_start(&self) -> bool {
        *self == RX_STOP_MODE::ClearStart
    }
    #[doc = "Stop when RX_START is cleared or on in_suc_eof."]
    #[inline(always)]
    pub fn is_eof_or_clear_start(&self) -> bool {
        *self == RX_STOP_MODE::EofOrClearStart
    }
    #[doc = "Stop when RX_START is cleared or when RX FIFO is full."]
    #[inline(always)]
    pub fn is_fifo_full_or_clear_start(&self) -> bool {
        *self == RX_STOP_MODE::FifoFullOrClearStart
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, RX_STOP_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Stop when RX_START is cleared."]
    #[inline(always)]
    pub fn clear_start(self) -> &'a mut REG::W {
        self.variant(RX_STOP_MODE::ClearStart)
    }
    #[doc = "Stop when RX_START is cleared or on in_suc_eof."]
    #[inline(always)]
    pub fn eof_or_clear_start(self) -> &'a mut REG::W {
        self.variant(RX_STOP_MODE::EofOrClearStart)
    }
    #[doc = "Stop when RX_START is cleared or when RX FIFO is full."]
    #[inline(always)]
    pub fn fifo_full_or_clear_start(self) -> &'a mut REG::W {
        self.variant(RX_STOP_MODE::FifoFullOrClearStart)
    }
}
#[doc = "I2S Rx bit endian. 1:small endian, the LSB is received first. 0:big endian, the MSB is received first.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RX_BIT_ORDER {
    #[doc = "0: MSB first."]
    MsbFirst = 0,
    #[doc = "1: LSB first."]
    LsbFirst = 1,
}
impl From<RX_BIT_ORDER> for bool {
    #[inline(always)]
    fn from(variant: RX_BIT_ORDER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RX_BIT_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_BIT_ORDER {
        match self.bits {
            false => RX_BIT_ORDER::MsbFirst,
            true => RX_BIT_ORDER::LsbFirst,
        }
    }
    #[doc = "MSB first."]
    #[inline(always)]
    pub fn is_msb_first(&self) -> bool {
        *self == RX_BIT_ORDER::MsbFirst
    }
    #[doc = "LSB first."]
    #[inline(always)]
    pub fn is_lsb_first(&self) -> bool {
        *self == RX_BIT_ORDER::LsbFirst
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RX_BIT_ORDER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "MSB first."]
    #[inline(always)]
    pub fn msb_first(self) -> &'a mut REG::W {
        self.variant(RX_BIT_ORDER::MsbFirst)
    }
    #[doc = "LSB first."]
    #[inline(always)]
    pub fn lsb_first(self) -> &'a mut REG::W {
        self.variant(RX_BIT_ORDER::LsbFirst)
    }
}
#[doc = "Configure the down sampling rate of PDM RX filter group1 module. 1: The down sampling rate is 128. 0: down sampling rate is 64.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RX_PDM_SINC_DSR_16_EN {
    #[doc = "0: Downsampling rate 64 (8S)."]
    Dsr64  = 0,
    #[doc = "1: Downsampling rate 128 (16S)."]
    Dsr128 = 1,
}
impl From<RX_PDM_SINC_DSR_16_EN> for bool {
    #[inline(always)]
    fn from(variant: RX_PDM_SINC_DSR_16_EN) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RX_PDM_SINC_DSR_16_EN> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_PDM_SINC_DSR_16_EN {
        match self.bits {
            false => RX_PDM_SINC_DSR_16_EN::Dsr64,
            true => RX_PDM_SINC_DSR_16_EN::Dsr128,
        }
    }
    #[doc = "Downsampling rate 64 (8S)."]
    #[inline(always)]
    pub fn is_dsr64(&self) -> bool {
        *self == RX_PDM_SINC_DSR_16_EN::Dsr64
    }
    #[doc = "Downsampling rate 128 (16S)."]
    #[inline(always)]
    pub fn is_dsr128(&self) -> bool {
        *self == RX_PDM_SINC_DSR_16_EN::Dsr128
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RX_PDM_SINC_DSR_16_EN>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Downsampling rate 64 (8S)."]
    #[inline(always)]
    pub fn dsr64(self) -> &'a mut REG::W {
        self.variant(RX_PDM_SINC_DSR_16_EN::Dsr64)
    }
    #[doc = "Downsampling rate 128 (16S)."]
    #[inline(always)]
    pub fn dsr128(self) -> &'a mut REG::W {
        self.variant(RX_PDM_SINC_DSR_16_EN::Dsr128)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 2 - Set this bit to start receiving data"]
    #[inline(always)]
    pub fn rx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to enable slave receiver mode"]
    #[inline(always)]
    pub fn rx_slave_mod(&self) -> crate::BitReader<RX_SLAVE_MOD> {
        <crate::BitReader<RX_SLAVE_MOD>>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to enable receiver in mono mode"]
    #[inline(always)]
    pub fn rx_mono(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 7 - I2S Rx byte endian, 1: low addr value to high addr. 0: low addr with low addr value."]
    #[inline(always)]
    pub fn rx_big_endian(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set 1 to update I2S RX registers from APB clock domain to I2S RX clock domain. This bit will be cleared by hardware after update register done."]
    #[inline(always)]
    pub fn rx_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - 1: The first channel data value is valid in I2S RX mono mode. 0: The second channel data value is valid in I2S RX mono mode."]
    #[inline(always)]
    pub fn rx_mono_fst_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - I2S RX compress/decompress configuration bit. & 0 (atol): A-Law decompress, 1 (ltoa) : A-Law compress, 2 (utol) : u-Law decompress, 3 (ltou) : u-Law compress. &"]
    #[inline(always)]
    pub fn rx_pcm_conf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bit 12 - Set this bit to bypass Compress/Decompress module for received data."]
    #[inline(always)]
    pub fn rx_pcm_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:14 - 0 : I2S Rx only stop when reg_rx_start is cleared. 1: Stop when reg_rx_start is 0 or in_suc_eof is 1. 2: Stop I2S RX when reg_rx_start is 0 or RX FIFO is full."]
    #[inline(always)]
    pub fn rx_stop_mode(&self) -> crate::FieldReader<RX_STOP_MODE> {
        <crate::FieldReader<RX_STOP_MODE>>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - 1: I2S RX left alignment mode. 0: I2S RX right alignment mode."]
    #[inline(always)]
    pub fn rx_left_align(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - 1: store 24 channel bits to 32 bits. 0:store 24 channel bits to 24 bits."]
    #[inline(always)]
    pub fn rx_24_fill_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - 0: WS should be 0 when receiving left channel data, and WS is 1in right channel. 1: WS should be 1 when receiving left channel data, and WS is 0in right channel."]
    #[inline(always)]
    pub fn rx_ws_idle_pol(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - I2S Rx bit endian. 1:small endian, the LSB is received first. 0:big endian, the MSB is received first."]
    #[inline(always)]
    pub fn rx_bit_order(&self) -> crate::BitReader<RX_BIT_ORDER> {
        <crate::BitReader<RX_BIT_ORDER>>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - 1: Enable I2S TDM Rx mode . 0: Disable."]
    #[inline(always)]
    pub fn rx_tdm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - 1: Enable I2S PDM Rx mode . 0: Disable."]
    #[inline(always)]
    pub fn rx_pdm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - 1: Enable PDM2PCM RX mode. 0: DIsable."]
    #[inline(always)]
    pub fn rx_pdm2pcm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Configure the down sampling rate of PDM RX filter group1 module. 1: The down sampling rate is 128. 0: down sampling rate is 64."]
    #[inline(always)]
    pub fn rx_pdm_sinc_dsr_16_en(&self) -> crate::BitReader<RX_PDM_SINC_DSR_16_EN> {
        <crate::BitReader<RX_PDM_SINC_DSR_16_EN>>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to reset receiver"]
    #[inline(always)]
    pub fn rx_reset(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset Rx AFIFO"]
    #[inline(always)]
    pub fn rx_fifo_reset(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to start receiving data"]
    #[inline(always)]
    pub fn rx_start(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to enable slave receiver mode"]
    #[inline(always)]
    pub fn rx_slave_mod(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC, RX_SLAVE_MOD> {
        <crate::BitWriter<'_, RX_CONF_SPEC, RX_SLAVE_MOD>>::new(self, 3)
    }
    #[doc = "Bit 5 - Set this bit to enable receiver in mono mode"]
    #[inline(always)]
    pub fn rx_mono(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 7 - I2S Rx byte endian, 1: low addr value to high addr. 0: low addr with low addr value."]
    #[inline(always)]
    pub fn rx_big_endian(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set 1 to update I2S RX registers from APB clock domain to I2S RX clock domain. This bit will be cleared by hardware after update register done."]
    #[inline(always)]
    pub fn rx_update(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - 1: The first channel data value is valid in I2S RX mono mode. 0: The second channel data value is valid in I2S RX mono mode."]
    #[inline(always)]
    pub fn rx_mono_fst_vld(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:11 - I2S RX compress/decompress configuration bit. & 0 (atol): A-Law decompress, 1 (ltoa) : A-Law compress, 2 (utol) : u-Law decompress, 3 (ltou) : u-Law compress. &"]
    #[inline(always)]
    pub fn rx_pcm_conf(&mut self) -> crate::FieldWriter<'_, RX_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, RX_CONF_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bit 12 - Set this bit to bypass Compress/Decompress module for received data."]
    #[inline(always)]
    pub fn rx_pcm_bypass(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:14 - 0 : I2S Rx only stop when reg_rx_start is cleared. 1: Stop when reg_rx_start is 0 or in_suc_eof is 1. 2: Stop I2S RX when reg_rx_start is 0 or RX FIFO is full."]
    #[inline(always)]
    pub fn rx_stop_mode(&mut self) -> crate::FieldWriter<'_, RX_CONF_SPEC, 2, RX_STOP_MODE> {
        <crate::FieldWriter<'_, RX_CONF_SPEC, 2, RX_STOP_MODE>>::new(self, 13)
    }
    #[doc = "Bit 15 - 1: I2S RX left alignment mode. 0: I2S RX right alignment mode."]
    #[inline(always)]
    pub fn rx_left_align(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 1: store 24 channel bits to 32 bits. 0:store 24 channel bits to 24 bits."]
    #[inline(always)]
    pub fn rx_24_fill_en(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - 0: WS should be 0 when receiving left channel data, and WS is 1in right channel. 1: WS should be 1 when receiving left channel data, and WS is 0in right channel."]
    #[inline(always)]
    pub fn rx_ws_idle_pol(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - I2S Rx bit endian. 1:small endian, the LSB is received first. 0:big endian, the MSB is received first."]
    #[inline(always)]
    pub fn rx_bit_order(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC, RX_BIT_ORDER> {
        <crate::BitWriter<'_, RX_CONF_SPEC, RX_BIT_ORDER>>::new(self, 18)
    }
    #[doc = "Bit 19 - 1: Enable I2S TDM Rx mode . 0: Disable."]
    #[inline(always)]
    pub fn rx_tdm_en(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - 1: Enable I2S PDM Rx mode . 0: Disable."]
    #[inline(always)]
    pub fn rx_pdm_en(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - 1: Enable PDM2PCM RX mode. 0: DIsable."]
    #[inline(always)]
    pub fn rx_pdm2pcm_en(&mut self) -> crate::BitWriter<'_, RX_CONF_SPEC> {
        <crate::BitWriter<'_, RX_CONF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configure the down sampling rate of PDM RX filter group1 module. 1: The down sampling rate is 128. 0: down sampling rate is 64."]
    #[inline(always)]
    pub fn rx_pdm_sinc_dsr_16_en(
        &mut self,
    ) -> crate::BitWriter<'_, RX_CONF_SPEC, RX_PDM_SINC_DSR_16_EN> {
        <crate::BitWriter<'_, RX_CONF_SPEC, RX_PDM_SINC_DSR_16_EN>>::new(self, 22)
    }
}
#[doc = "`RX_CONF` register"]
pub struct RX_CONF_SPEC;
unsafe impl crate::RegisterSpec for RX_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x9600;
}
