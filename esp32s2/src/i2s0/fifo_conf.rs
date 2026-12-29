#[doc = "Register `FIFO_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FIFO_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Transmitter FIFO mode configuration bits\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FIFO_MOD {
    #[doc = "0: 8/16-bit dual channel mode."]
    Dual16bit   = 0,
    #[doc = "1: 8/16-bit mono mode."]
    Single16bit = 1,
    #[doc = "2: 24/32-bit dual channel mode."]
    Dual32bit   = 2,
    #[doc = "3: 24/32-bit mono mode."]
    Single32bit = 3,
}
impl From<FIFO_MOD> for u8 {
    #[inline(always)]
    fn from(variant: FIFO_MOD) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FIFO_MOD {
    type Ux = u8;
}
impl crate::IsEnum for FIFO_MOD {}
impl crate::FieldReader<FIFO_MOD> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FIFO_MOD> {
        match self.bits {
            0 => Some(FIFO_MOD::Dual16bit),
            1 => Some(FIFO_MOD::Single16bit),
            2 => Some(FIFO_MOD::Dual32bit),
            3 => Some(FIFO_MOD::Single32bit),
            _ => None,
        }
    }
    #[doc = "8/16-bit dual channel mode."]
    #[inline(always)]
    pub fn is_dual16bit(&self) -> bool {
        *self == FIFO_MOD::Dual16bit
    }
    #[doc = "8/16-bit mono mode."]
    #[inline(always)]
    pub fn is_single16bit(&self) -> bool {
        *self == FIFO_MOD::Single16bit
    }
    #[doc = "24/32-bit dual channel mode."]
    #[inline(always)]
    pub fn is_dual32bit(&self) -> bool {
        *self == FIFO_MOD::Dual32bit
    }
    #[doc = "24/32-bit mono mode."]
    #[inline(always)]
    pub fn is_single32bit(&self) -> bool {
        *self == FIFO_MOD::Single32bit
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, FIFO_MOD>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "8/16-bit dual channel mode."]
    #[inline(always)]
    pub fn dual16bit(self) -> &'a mut REG::W {
        self.variant(FIFO_MOD::Dual16bit)
    }
    #[doc = "8/16-bit mono mode."]
    #[inline(always)]
    pub fn single16bit(self) -> &'a mut REG::W {
        self.variant(FIFO_MOD::Single16bit)
    }
    #[doc = "24/32-bit dual channel mode."]
    #[inline(always)]
    pub fn dual32bit(self) -> &'a mut REG::W {
        self.variant(FIFO_MOD::Dual32bit)
    }
    #[doc = "24/32-bit mono mode."]
    #[inline(always)]
    pub fn single32bit(self) -> &'a mut REG::W {
        self.variant(FIFO_MOD::Single32bit)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - I2S_RX_TAKE_DATA_INT is triggered when the left and right channel data number in RX FIFO is larger than the value of I2S_RX_DATA_NUM\\[5:0\\]. (RX FIFO is almost full threshold.)"]
    #[inline(always)]
    pub fn rx_data_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - I2S_TX_PUT_DATA_INT is triggered when the left and right channel data number in TX FIFO is smaller than the value of I2S_TX_DATA_NUM\\[5:0\\]. (TX FIFO is almost empty threshold.)"]
    #[inline(always)]
    pub fn tx_data_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bit 12 - Set this bit to enable I2S DMA mode."]
    #[inline(always)]
    pub fn dscr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:15 - Transmitter FIFO mode configuration bits"]
    #[inline(always)]
    pub fn tx_fifo_mod(&self) -> crate::FieldReader<FIFO_MOD> {
        <crate::FieldReader<FIFO_MOD>>::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bits 16:18 - Receiver FIFO mode configuration bits"]
    #[inline(always)]
    pub fn rx_fifo_mod(&self) -> crate::FieldReader<FIFO_MOD> {
        <crate::FieldReader<FIFO_MOD>>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19 - The bit should always be set to 1"]
    #[inline(always)]
    pub fn tx_fifo_mod_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - The bit should always be set to 1"]
    #[inline(always)]
    pub fn rx_fifo_mod_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - force write back rx data to memory"]
    #[inline(always)]
    pub fn rx_fifo_sync(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Only useful in rx 24bit mode. 1: the high 24 bits are effective in i2s fifo 0: the low 24 bits are effective in i2s fifo"]
    #[inline(always)]
    pub fn rx_24msb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Only useful in tx 24bit mode. 1: the high 24 bits are effective in i2s fifo 0: the low 24 bits are effective in i2s fifo"]
    #[inline(always)]
    pub fn tx_24msb_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:5 - I2S_RX_TAKE_DATA_INT is triggered when the left and right channel data number in RX FIFO is larger than the value of I2S_RX_DATA_NUM\\[5:0\\]. (RX FIFO is almost full threshold.)"]
    #[inline(always)]
    pub fn rx_data_num(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11 - I2S_TX_PUT_DATA_INT is triggered when the left and right channel data number in TX FIFO is smaller than the value of I2S_TX_DATA_NUM\\[5:0\\]. (TX FIFO is almost empty threshold.)"]
    #[inline(always)]
    pub fn tx_data_num(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bit 12 - Set this bit to enable I2S DMA mode."]
    #[inline(always)]
    pub fn dscr_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:15 - Transmitter FIFO mode configuration bits"]
    #[inline(always)]
    pub fn tx_fifo_mod(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 3, FIFO_MOD> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 3, FIFO_MOD>>::new(self, 13)
    }
    #[doc = "Bits 16:18 - Receiver FIFO mode configuration bits"]
    #[inline(always)]
    pub fn rx_fifo_mod(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 3, FIFO_MOD> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 3, FIFO_MOD>>::new(self, 16)
    }
    #[doc = "Bit 19 - The bit should always be set to 1"]
    #[inline(always)]
    pub fn tx_fifo_mod_force_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - The bit should always be set to 1"]
    #[inline(always)]
    pub fn rx_fifo_mod_force_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - force write back rx data to memory"]
    #[inline(always)]
    pub fn rx_fifo_sync(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Only useful in rx 24bit mode. 1: the high 24 bits are effective in i2s fifo 0: the low 24 bits are effective in i2s fifo"]
    #[inline(always)]
    pub fn rx_24msb_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Only useful in tx 24bit mode. 1: the high 24 bits are effective in i2s fifo 0: the low 24 bits are effective in i2s fifo"]
    #[inline(always)]
    pub fn tx_24msb_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 23)
    }
}
#[doc = "`FIFO_CONF` register"]
pub struct FIFO_CONF_SPEC;
unsafe impl crate::RegisterSpec for FIFO_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1820;
}
