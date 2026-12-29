#[doc = "Register `SLAVE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLAVE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1: slave mode 0: master mode.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MODE {
    #[doc = "0: Master mode."]
    Master = 0,
    #[doc = "1: Slave mode."]
    Slave  = 1,
}
impl From<MODE> for bool {
    #[inline(always)]
    fn from(variant: MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MODE {
        match self.bits {
            false => MODE::Master,
            true => MODE::Slave,
        }
    }
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn is_master(&self) -> bool {
        *self == MODE::Master
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn is_slave(&self) -> bool {
        *self == MODE::Slave
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn master(self) -> &'a mut REG::W {
        self.variant(MODE::Master)
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn slave(self) -> &'a mut REG::W {
        self.variant(MODE::Slave)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - The interrupt raw bit for the completion of read-buffer operation in the slave mode."]
    #[inline(always)]
    pub fn slv_rd_buf_done(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The interrupt raw bit for the completion of write-buffer operation in the slave mode."]
    #[inline(always)]
    pub fn slv_wr_buf_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The interrupt raw bit for the completion of read-status operation in the slave mode."]
    #[inline(always)]
    pub fn slv_rd_sta_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The interrupt raw bit for the completion of write-status operation in the slave mode."]
    #[inline(always)]
    pub fn slv_wr_sta_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The interrupt raw bit for the completion of any operation in both the master mode and the slave mode."]
    #[inline(always)]
    pub fn trans_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The interrupt enable bit for the SPI_SLV_RD_BUF_INT interrupt."]
    #[inline(always)]
    pub fn slv_rd_buf_inten(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The interrupt enable bit for the SPI_SLV_WR_BUF_INT interrupt."]
    #[inline(always)]
    pub fn slv_wr_buf_inten(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The interrupt enable bit for the SPI_SLV_RD_STA_INT interrupt."]
    #[inline(always)]
    pub fn slv_rd_sta_inten(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The interrupt enable bit for the SPI_SLV_WR_STA_INT interrupt."]
    #[inline(always)]
    pub fn slv_wr_sta_inten(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The interrupt enable bit for the SPI_TRANS_DONE_INT interrupt."]
    #[inline(always)]
    pub fn trans_inten(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - In the slave mode this bits used to synchronize the input spi cs signal and eliminate spi cs jitter."]
    #[inline(always)]
    pub fn cs_i_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 17:19 - In the slave mode it is the value of command."]
    #[inline(always)]
    pub fn slv_last_command(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bits 20:22 - In the slave mode it is the state of spi state machine."]
    #[inline(always)]
    pub fn slv_last_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 23:26 - The operations counter in both the master mode and the slave mode. 4: read-status"]
    #[inline(always)]
    pub fn trans_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x0f) as u8)
    }
    #[doc = "Bit 27 - 1: slave mode commands are defined in SPI_SLAVE3. 0: slave mode commands are fixed as: 1: write-status 2: write-buffer and 3: read-buffer."]
    #[inline(always)]
    pub fn slv_cmd_define(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - write and read status enable in the slave mode"]
    #[inline(always)]
    pub fn slv_wr_rd_sta_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - write and read buffer enable in the slave mode"]
    #[inline(always)]
    pub fn slv_wr_rd_buf_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 1: slave mode 0: master mode."]
    #[inline(always)]
    pub fn mode(&self) -> crate::BitReader<MODE> {
        <crate::BitReader<MODE>>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Software reset enable, reset the spi clock line cs line and data lines."]
    #[inline(always)]
    pub fn sync_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The interrupt raw bit for the completion of read-buffer operation in the slave mode."]
    #[inline(always)]
    pub fn slv_rd_buf_done(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The interrupt raw bit for the completion of write-buffer operation in the slave mode."]
    #[inline(always)]
    pub fn slv_wr_buf_done(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The interrupt raw bit for the completion of read-status operation in the slave mode."]
    #[inline(always)]
    pub fn slv_rd_sta_done(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The interrupt raw bit for the completion of write-status operation in the slave mode."]
    #[inline(always)]
    pub fn slv_wr_sta_done(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The interrupt raw bit for the completion of any operation in both the master mode and the slave mode."]
    #[inline(always)]
    pub fn trans_done(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The interrupt enable bit for the SPI_SLV_RD_BUF_INT interrupt."]
    #[inline(always)]
    pub fn slv_rd_buf_inten(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The interrupt enable bit for the SPI_SLV_WR_BUF_INT interrupt."]
    #[inline(always)]
    pub fn slv_wr_buf_inten(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The interrupt enable bit for the SPI_SLV_RD_STA_INT interrupt."]
    #[inline(always)]
    pub fn slv_rd_sta_inten(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The interrupt enable bit for the SPI_SLV_WR_STA_INT interrupt."]
    #[inline(always)]
    pub fn slv_wr_sta_inten(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The interrupt enable bit for the SPI_TRANS_DONE_INT interrupt."]
    #[inline(always)]
    pub fn trans_inten(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:11 - In the slave mode this bits used to synchronize the input spi cs signal and eliminate spi cs jitter."]
    #[inline(always)]
    pub fn cs_i_mode(&mut self) -> crate::FieldWriter<'_, SLAVE_SPEC, 2> {
        <crate::FieldWriter<'_, SLAVE_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bit 27 - 1: slave mode commands are defined in SPI_SLAVE3. 0: slave mode commands are fixed as: 1: write-status 2: write-buffer and 3: read-buffer."]
    #[inline(always)]
    pub fn slv_cmd_define(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - write and read status enable in the slave mode"]
    #[inline(always)]
    pub fn slv_wr_rd_sta_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - write and read buffer enable in the slave mode"]
    #[inline(always)]
    pub fn slv_wr_rd_buf_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - 1: slave mode 0: master mode."]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC, MODE> {
        <crate::BitWriter<'_, SLAVE_SPEC, MODE>>::new(self, 30)
    }
    #[doc = "Bit 31 - Software reset enable, reset the spi clock line cs line and data lines."]
    #[inline(always)]
    pub fn sync_reset(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 31)
    }
}
#[doc = "`SLAVE` register"]
pub struct SLAVE_SPEC;
unsafe impl crate::RegisterSpec for SLAVE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x20;
}
