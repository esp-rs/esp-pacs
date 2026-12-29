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
#[doc = "SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on. Can be configured in CONF state.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_MODE {
    #[doc = "0: SPI clock is off when CS becomes inactive."]
    OffWhenCsInactive = 0,
    #[doc = "1: SPI clock is delayed 1 cycle after CS becomes inactive."]
    Delayed1cycle     = 1,
    #[doc = "2: SPI clock is delayed 2 cycles after CS becomes inactive."]
    Delayed2cycles    = 2,
    #[doc = "3: SPI clock is always on."]
    AlwaysOn          = 3,
}
impl From<CLK_MODE> for u8 {
    #[inline(always)]
    fn from(variant: CLK_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_MODE {
    type Ux = u8;
}
impl crate::IsEnum for CLK_MODE {}
impl crate::FieldReader<CLK_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_MODE {
        match self.bits {
            0 => CLK_MODE::OffWhenCsInactive,
            1 => CLK_MODE::Delayed1cycle,
            2 => CLK_MODE::Delayed2cycles,
            3 => CLK_MODE::AlwaysOn,
            _ => unreachable!(),
        }
    }
    #[doc = "SPI clock is off when CS becomes inactive."]
    #[inline(always)]
    pub fn is_off_when_cs_inactive(&self) -> bool {
        *self == CLK_MODE::OffWhenCsInactive
    }
    #[doc = "SPI clock is delayed 1 cycle after CS becomes inactive."]
    #[inline(always)]
    pub fn is_delayed1cycle(&self) -> bool {
        *self == CLK_MODE::Delayed1cycle
    }
    #[doc = "SPI clock is delayed 2 cycles after CS becomes inactive."]
    #[inline(always)]
    pub fn is_delayed2cycles(&self) -> bool {
        *self == CLK_MODE::Delayed2cycles
    }
    #[doc = "SPI clock is always on."]
    #[inline(always)]
    pub fn is_always_on(&self) -> bool {
        *self == CLK_MODE::AlwaysOn
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "SPI clock is off when CS becomes inactive."]
    #[inline(always)]
    pub fn off_when_cs_inactive(self) -> &'a mut REG::W {
        self.variant(CLK_MODE::OffWhenCsInactive)
    }
    #[doc = "SPI clock is delayed 1 cycle after CS becomes inactive."]
    #[inline(always)]
    pub fn delayed1cycle(self) -> &'a mut REG::W {
        self.variant(CLK_MODE::Delayed1cycle)
    }
    #[doc = "SPI clock is delayed 2 cycles after CS becomes inactive."]
    #[inline(always)]
    pub fn delayed2cycles(self) -> &'a mut REG::W {
        self.variant(CLK_MODE::Delayed2cycles)
    }
    #[doc = "SPI clock is always on."]
    #[inline(always)]
    pub fn always_on(self) -> &'a mut REG::W {
        self.variant(CLK_MODE::AlwaysOn)
    }
}
#[doc = "Set SPI work mode. 1: slave mode 0: master mode.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MODE {
    #[doc = "0: SPI master mode."]
    Master = 0,
    #[doc = "1: SPI slave mode."]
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
    #[doc = "SPI master mode."]
    #[inline(always)]
    pub fn is_master(&self) -> bool {
        *self == MODE::Master
    }
    #[doc = "SPI slave mode."]
    #[inline(always)]
    pub fn is_slave(&self) -> bool {
        *self == MODE::Slave
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "SPI master mode."]
    #[inline(always)]
    pub fn master(self) -> &'a mut REG::W {
        self.variant(MODE::Master)
    }
    #[doc = "SPI slave mode."]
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
    #[doc = "Bits 0:1 - SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on. Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_mode(&self) -> crate::FieldReader<CLK_MODE> {
        <crate::FieldReader<CLK_MODE>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - {CPOL, CPHA},1: support spi clk mode 1 and 3, first edge output data B\\[0\\]/B\\[7\\]. 0: support spi clk mode 0 and 2, first edge output data B\\[1\\]/B\\[6\\]."]
    #[inline(always)]
    pub fn clk_mode_13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - It saves half a cycle when tsck is the same as rsck. 1: output data at rsck posedge 0: output data at tsck posedge"]
    #[inline(always)]
    pub fn rsck_data_out(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 8 - 1: SPI_SLV_DATA_BITLEN stores data bit length of master-read-slave data length in DMA controlled mode(Rd_DMA). 0: others"]
    #[inline(always)]
    pub fn slv_rddma_bitlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - 1: SPI_SLV_DATA_BITLEN stores data bit length of master-write-to-slave data length in DMA controlled mode(Wr_DMA). 0: others"]
    #[inline(always)]
    pub fn slv_wrdma_bitlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - 1: SPI_SLV_DATA_BITLEN stores data bit length of master-read-slave data length in CPU controlled mode(Rd_BUF). 0: others"]
    #[inline(always)]
    pub fn slv_rdbuf_bitlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - 1: SPI_SLV_DATA_BITLEN stores data bit length of master-write-to-slave data length in CPU controlled mode(Wr_BUF). 0: others"]
    #[inline(always)]
    pub fn slv_wrbuf_bitlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:19 - Represents the effective bit of the last received data byte in SPI slave FD and HD mode."]
    #[inline(always)]
    pub fn slv_last_byte_strb(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 22:25 - The magic value of BM table in master DMA seg-trans."]
    #[inline(always)]
    pub fn dma_seg_magic_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x0f) as u8)
    }
    #[doc = "Bit 26 - Set SPI work mode. 1: slave mode 0: master mode."]
    #[inline(always)]
    pub fn mode(&self) -> crate::BitReader<MODE> {
        <crate::BitReader<MODE>>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28 - 1: Enable the DMA CONF phase of current seg-trans operation, which means seg-trans will start. 0: This is not seg-trans mode."]
    #[inline(always)]
    pub fn usr_conf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - In master full-duplex mode, 1: GP-SPI will wait DMA TX data is ready before starting SPI transfer. 0: GP-SPI does not wait DMA TX data before starting SPI transfer."]
    #[inline(always)]
    pub fn mst_fd_wait_dma_tx_data(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1 - SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on. Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_mode(&mut self) -> crate::FieldWriter<'_, SLAVE_SPEC, 2, CLK_MODE, crate::Safe> {
        <crate::FieldWriter<'_, SLAVE_SPEC, 2, CLK_MODE, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 2 - {CPOL, CPHA},1: support spi clk mode 1 and 3, first edge output data B\\[0\\]/B\\[7\\]. 0: support spi clk mode 0 and 2, first edge output data B\\[1\\]/B\\[6\\]."]
    #[inline(always)]
    pub fn clk_mode_13(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - It saves half a cycle when tsck is the same as rsck. 1: output data at rsck posedge 0: output data at tsck posedge"]
    #[inline(always)]
    pub fn rsck_data_out(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 8 - 1: SPI_SLV_DATA_BITLEN stores data bit length of master-read-slave data length in DMA controlled mode(Rd_DMA). 0: others"]
    #[inline(always)]
    pub fn slv_rddma_bitlen_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - 1: SPI_SLV_DATA_BITLEN stores data bit length of master-write-to-slave data length in DMA controlled mode(Wr_DMA). 0: others"]
    #[inline(always)]
    pub fn slv_wrdma_bitlen_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - 1: SPI_SLV_DATA_BITLEN stores data bit length of master-read-slave data length in CPU controlled mode(Rd_BUF). 0: others"]
    #[inline(always)]
    pub fn slv_rdbuf_bitlen_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - 1: SPI_SLV_DATA_BITLEN stores data bit length of master-write-to-slave data length in CPU controlled mode(Wr_BUF). 0: others"]
    #[inline(always)]
    pub fn slv_wrbuf_bitlen_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 22:25 - The magic value of BM table in master DMA seg-trans."]
    #[inline(always)]
    pub fn dma_seg_magic_value(&mut self) -> crate::FieldWriter<'_, SLAVE_SPEC, 4> {
        <crate::FieldWriter<'_, SLAVE_SPEC, 4>>::new(self, 22)
    }
    #[doc = "Bit 26 - Set SPI work mode. 1: slave mode 0: master mode."]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC, MODE> {
        <crate::BitWriter<'_, SLAVE_SPEC, MODE>>::new(self, 26)
    }
    #[doc = "Bit 27 - Software reset enable, reset the spi clock line cs line and data lines. Can be configured in CONF state."]
    #[inline(always)]
    pub fn soft_reset(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - 1: Enable the DMA CONF phase of current seg-trans operation, which means seg-trans will start. 0: This is not seg-trans mode."]
    #[inline(always)]
    pub fn usr_conf(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - In master full-duplex mode, 1: GP-SPI will wait DMA TX data is ready before starting SPI transfer. 0: GP-SPI does not wait DMA TX data before starting SPI transfer."]
    #[inline(always)]
    pub fn mst_fd_wait_dma_tx_data(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 29)
    }
}
#[doc = "`SLAVE` register"]
pub struct SLAVE_SPEC;
unsafe impl crate::RegisterSpec for SLAVE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0280_0000;
}
