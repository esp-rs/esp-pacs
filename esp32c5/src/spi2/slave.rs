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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures SPI clock mode.\\\\ 0: SPI clock is off when CS becomes inactive.\\\\ 1: SPI clock is delayed one cycle after CS becomes inactive.\\\\ 2: SPI clock is delayed two cycles after CS becomes inactive.\\\\ 3: SPI clock is always on.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Configure clock mode.\\\\ 0: Support SPI clock mode 0 or 2. See Table <a href=\"table:clock_pol_slave\">link</a>.\\\\ 1: Support SPI clock mode 1 or 3. See Table <a href=\"table:clock_pol_slave\">link</a>.\\\\"]
    #[inline(always)]
    pub fn clk_mode_13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures the edge of output data.\\\\ 0: Output data at TSCK rising edge.\\\\ 1: Output data at RSCK rising edge.\\\\"]
    #[inline(always)]
    pub fn rsck_data_out(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to use SPI_SLV_DATA_BITLEN to store the data bit length of Rd_DMA transfer.\\\\ 0: Not use\\\\ 1: Use\\\\"]
    #[inline(always)]
    pub fn slv_rddma_bitlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether or not to use SPI_SLV_DATA_BITLEN to store the data bit length of Wr_DMA transfer.\\\\ 0: Not use\\\\ 1: Use\\\\"]
    #[inline(always)]
    pub fn slv_wrdma_bitlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures whether or not to use SPI_SLV_DATA_BITLEN to store the data bit length of Rd_BUF transfer.\\\\ 0: Not use\\\\ 1: Use\\\\"]
    #[inline(always)]
    pub fn slv_rdbuf_bitlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures whether or not to use SPI_SLV_DATA_BITLEN to store the data bit length of Wr_BUF transfer.\\\\ 0: Not use\\\\ 1: Use\\\\"]
    #[inline(always)]
    pub fn slv_wrbuf_bitlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:19 - Represents the effective bit of the last received data byte in SPI slave FD and HD mode."]
    #[inline(always)]
    pub fn slv_last_byte_strb(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 22:25 - Configures the magic value of BM table in DMA-controlled configurable segmented transfer."]
    #[inline(always)]
    pub fn dma_seg_magic_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x0f) as u8)
    }
    #[doc = "Bit 26 - Configures SPI work mode.\\\\ 0: Master\\\\ 1: Slave\\\\"]
    #[inline(always)]
    pub fn mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28 - Configures whether or not to enable the CONF state of current DMA-controlled configurable segmented transfer.\\\\ 0: No effect, which means the current transfer is not a configurable segmented transfer.\\\\ 1: Enable, which means a configurable segmented transfer is started.\\\\"]
    #[inline(always)]
    pub fn usr_conf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures whether or not to wait DMA TX data gets ready before starting SPI transfer in master full-duplex transfer.\\\\ 0: Not wait\\\\ 1: Wait\\\\"]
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
    #[doc = "Bits 0:1 - Configures SPI clock mode.\\\\ 0: SPI clock is off when CS becomes inactive.\\\\ 1: SPI clock is delayed one cycle after CS becomes inactive.\\\\ 2: SPI clock is delayed two cycles after CS becomes inactive.\\\\ 3: SPI clock is always on.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_mode(&mut self) -> crate::FieldWriter<'_, SLAVE_SPEC, 2> {
        <crate::FieldWriter<'_, SLAVE_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Configure clock mode.\\\\ 0: Support SPI clock mode 0 or 2. See Table <a href=\"table:clock_pol_slave\">link</a>.\\\\ 1: Support SPI clock mode 1 or 3. See Table <a href=\"table:clock_pol_slave\">link</a>.\\\\"]
    #[inline(always)]
    pub fn clk_mode_13(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures the edge of output data.\\\\ 0: Output data at TSCK rising edge.\\\\ 1: Output data at RSCK rising edge.\\\\"]
    #[inline(always)]
    pub fn rsck_data_out(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 8 - Configures whether or not to use SPI_SLV_DATA_BITLEN to store the data bit length of Rd_DMA transfer.\\\\ 0: Not use\\\\ 1: Use\\\\"]
    #[inline(always)]
    pub fn slv_rddma_bitlen_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to use SPI_SLV_DATA_BITLEN to store the data bit length of Wr_DMA transfer.\\\\ 0: Not use\\\\ 1: Use\\\\"]
    #[inline(always)]
    pub fn slv_wrdma_bitlen_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to use SPI_SLV_DATA_BITLEN to store the data bit length of Rd_BUF transfer.\\\\ 0: Not use\\\\ 1: Use\\\\"]
    #[inline(always)]
    pub fn slv_rdbuf_bitlen_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to use SPI_SLV_DATA_BITLEN to store the data bit length of Wr_BUF transfer.\\\\ 0: Not use\\\\ 1: Use\\\\"]
    #[inline(always)]
    pub fn slv_wrbuf_bitlen_en(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 22:25 - Configures the magic value of BM table in DMA-controlled configurable segmented transfer."]
    #[inline(always)]
    pub fn dma_seg_magic_value(&mut self) -> crate::FieldWriter<'_, SLAVE_SPEC, 4> {
        <crate::FieldWriter<'_, SLAVE_SPEC, 4>>::new(self, 22)
    }
    #[doc = "Bit 26 - Configures SPI work mode.\\\\ 0: Master\\\\ 1: Slave\\\\"]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configures whether to reset the SPI clock line, CS line, and data line via software.\\\\ 0: Not reset\\\\ 1: Reset\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn soft_reset(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether or not to enable the CONF state of current DMA-controlled configurable segmented transfer.\\\\ 0: No effect, which means the current transfer is not a configurable segmented transfer.\\\\ 1: Enable, which means a configurable segmented transfer is started.\\\\"]
    #[inline(always)]
    pub fn usr_conf(&mut self) -> crate::BitWriter<'_, SLAVE_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether or not to wait DMA TX data gets ready before starting SPI transfer in master full-duplex transfer.\\\\ 0: Not wait\\\\ 1: Wait\\\\"]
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
