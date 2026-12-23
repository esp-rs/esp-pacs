#[doc = "Register `CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "In read-data (MISO) phase 1: LSB first 0: MSB first\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BIT_ORDER {
    #[doc = "0: Most significant bit first."]
    MsbFirst = 0,
    #[doc = "1: Least significant bit first."]
    LsbFirst = 1,
}
impl From<BIT_ORDER> for bool {
    #[inline(always)]
    fn from(variant: BIT_ORDER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<BIT_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BIT_ORDER {
        match self.bits {
            false => BIT_ORDER::MsbFirst,
            true => BIT_ORDER::LsbFirst,
        }
    }
    #[doc = "Most significant bit first."]
    #[inline(always)]
    pub fn is_msb_first(&self) -> bool {
        *self == BIT_ORDER::MsbFirst
    }
    #[doc = "Least significant bit first."]
    #[inline(always)]
    pub fn is_lsb_first(&self) -> bool {
        *self == BIT_ORDER::LsbFirst
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, BIT_ORDER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Most significant bit first."]
    #[inline(always)]
    pub fn msb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::MsbFirst)
    }
    #[doc = "Least significant bit first."]
    #[inline(always)]
    pub fn lsb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::LsbFirst)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 10 - For SPI1 initialize crc32 module before writing encrypted data to flash. Active low."]
    #[inline(always)]
    pub fn fcs_crc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - For SPI1 enable crc32 when writing encrypted data to flash. 1: enable 0:disable"]
    #[inline(always)]
    pub fn tx_crc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - wait flash idle when program flash or erase flash. 1: enable 0: disable."]
    #[inline(always)]
    pub fn wait_flash_idle_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - This bit enable the bits: spi_fread_qio spi_fread_dio spi_fread_qout and spi_fread_dout. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fastrd_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - In the read operations read-data phase apply 2 signals. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fread_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - The Device ID is read out to SPI_RD_STATUS register, this bit combine with spi_flash_res bit. 1: enable 0: disable."]
    #[inline(always)]
    pub fn resandres(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 20 - In the read operations read-data phase apply 4 signals. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fread_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Write protect signal output when SPI is idle. 1: output high 0: output low."]
    #[inline(always)]
    pub fn wp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - two bytes data will be written to status register when it is set. 1: enable 0: disable."]
    #[inline(always)]
    pub fn wrsr_2b(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - In the read operations address phase and read-data phase apply 2 signals. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fread_dio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - In the read operations address phase and read-data phase apply 4 signals. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fread_qio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - In read-data (MISO) phase 1: LSB first 0: MSB first"]
    #[inline(always)]
    pub fn rd_bit_order(&self) -> crate::BitReader<BIT_ORDER> {
        <crate::BitReader<BIT_ORDER>>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - In command address write-data (MOSI) phases 1: LSB firs 0: MSB first"]
    #[inline(always)]
    pub fn wr_bit_order(&self) -> crate::BitReader<BIT_ORDER> {
        <crate::BitReader<BIT_ORDER>>::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 10 - For SPI1 initialize crc32 module before writing encrypted data to flash. Active low."]
    #[inline(always)]
    pub fn fcs_crc_en(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - For SPI1 enable crc32 when writing encrypted data to flash. 1: enable 0:disable"]
    #[inline(always)]
    pub fn tx_crc_en(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - wait flash idle when program flash or erase flash. 1: enable 0: disable."]
    #[inline(always)]
    pub fn wait_flash_idle_en(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - This bit enable the bits: spi_fread_qio spi_fread_dio spi_fread_qout and spi_fread_dout. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fastrd_mode(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - In the read operations read-data phase apply 2 signals. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fread_dual(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - The Device ID is read out to SPI_RD_STATUS register, this bit combine with spi_flash_res bit. 1: enable 0: disable."]
    #[inline(always)]
    pub fn resandres(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 20 - In the read operations read-data phase apply 4 signals. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fread_quad(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Write protect signal output when SPI is idle. 1: output high 0: output low."]
    #[inline(always)]
    pub fn wp(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - two bytes data will be written to status register when it is set. 1: enable 0: disable."]
    #[inline(always)]
    pub fn wrsr_2b(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - In the read operations address phase and read-data phase apply 2 signals. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fread_dio(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - In the read operations address phase and read-data phase apply 4 signals. 1: enable 0: disable."]
    #[inline(always)]
    pub fn fread_qio(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - In read-data (MISO) phase 1: LSB first 0: MSB first"]
    #[inline(always)]
    pub fn rd_bit_order(&mut self) -> crate::BitWriter<'_, CTRL_SPEC, BIT_ORDER> {
        <crate::BitWriter<'_, CTRL_SPEC, BIT_ORDER>>::new(self, 25)
    }
    #[doc = "Bit 26 - In command address write-data (MOSI) phases 1: LSB firs 0: MSB first"]
    #[inline(always)]
    pub fn wr_bit_order(&mut self) -> crate::BitWriter<'_, CTRL_SPEC, BIT_ORDER> {
        <crate::BitWriter<'_, CTRL_SPEC, BIT_ORDER>>::new(self, 26)
    }
}
#[doc = "`CTRL` register"]
pub struct CTRL_SPEC;
unsafe impl crate::RegisterSpec for CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0020_a400;
}
