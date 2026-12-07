#[doc = "Register `CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL1` writer"]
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
    #[doc = "Bits 0:1 - SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on."]
    #[inline(always)]
    pub fn clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:11"]
    #[inline(always)]
    pub fn cs_hold_dly_res(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x03ff) as u16)
    }
    #[doc = "Bits 12:21"]
    #[inline(always)]
    pub fn cs_hold_dly_per(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bit 22 - 1: MSPI supports ARSIZE 0~3. When ARSIZE =0~2, MSPI read address is 4*n and reply the real AXI read data back. 0: When ARSIZE 0~1, MSPI reply SLV_ERR."]
    #[inline(always)]
    pub fn ar_size0_1_support_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - 1: MSPI supports AWSIZE 0~3. 0: When AWSIZE 0~1, MSPI reply SLV_ERR."]
    #[inline(always)]
    pub fn aw_size0_1_support_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - 1: RRESP is SLV_ERR when there is a ECC error in AXI read data. 0: RRESP is OKAY when there is a ECC error in AXI read data. The ECC error information is recorded in SPI_MEM_ECC_ERR_ADDR_REG."]
    #[inline(always)]
    pub fn rresp_ecc_err_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Set this bit to enable AXI Read Splice-transfer."]
    #[inline(always)]
    pub fn ar_splice_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Set this bit to enable AXI Write Splice-transfer."]
    #[inline(always)]
    pub fn aw_splice_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - When SPI_MEM_DUAL_RAM_EN is 0 and SPI_MEM_RAM0_EN is 1, only EXT_RAM0 will be accessed. When SPI_MEM_DUAL_RAM_EN is 0 and SPI_MEM_RAM0_EN is 0, only EXT_RAM1 will be accessed. When SPI_MEM_DUAL_RAM_EN is 1, EXT_RAM0 and EXT_RAM1 will be accessed at the same time."]
    #[inline(always)]
    pub fn ram0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Set this bit to enable DUAL-RAM mode, EXT_RAM0 and EXT_RAM1 will be accessed at the same time."]
    #[inline(always)]
    pub fn dual_ram_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set this bit to write data faster, do not wait write data has been stored in tx_bus_fifo_l2. It will wait 4*T_clk_ctrl to insure the write data has been stored in tx_bus_fifo_l2."]
    #[inline(always)]
    pub fn fast_write_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1 - SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on."]
    #[inline(always)]
    pub fn clk_mode(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:11"]
    #[inline(always)]
    pub fn cs_hold_dly_res(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 10, u16>>::new(self, 2)
    }
    #[doc = "Bits 12:21"]
    #[inline(always)]
    pub fn cs_hold_dly_per(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 10, u16>>::new(self, 12)
    }
    #[doc = "Bit 22 - 1: MSPI supports ARSIZE 0~3. When ARSIZE =0~2, MSPI read address is 4*n and reply the real AXI read data back. 0: When ARSIZE 0~1, MSPI reply SLV_ERR."]
    #[inline(always)]
    pub fn ar_size0_1_support_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - 1: MSPI supports AWSIZE 0~3. 0: When AWSIZE 0~1, MSPI reply SLV_ERR."]
    #[inline(always)]
    pub fn aw_size0_1_support_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - 1: RRESP is SLV_ERR when there is a ECC error in AXI read data. 0: RRESP is OKAY when there is a ECC error in AXI read data. The ECC error information is recorded in SPI_MEM_ECC_ERR_ADDR_REG."]
    #[inline(always)]
    pub fn rresp_ecc_err_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Set this bit to enable AXI Read Splice-transfer."]
    #[inline(always)]
    pub fn ar_splice_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Set this bit to enable AXI Write Splice-transfer."]
    #[inline(always)]
    pub fn aw_splice_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 29 - Set this bit to write data faster, do not wait write data has been stored in tx_bus_fifo_l2. It will wait 4*T_clk_ctrl to insure the write data has been stored in tx_bus_fifo_l2."]
    #[inline(always)]
    pub fn fast_write_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - The synchronous reset signal for SPI0 RX AFIFO and all the AES_MSPI SYNC FIFO to receive signals from AXI. Set this bit to reset these FIFO."]
    #[inline(always)]
    pub fn rxfifo_rst(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - The synchronous reset signal for SPI0 TX AFIFO and all the AES_MSPI SYNC FIFO to send signals to AXI. Set this bit to reset these FIFO."]
    #[inline(always)]
    pub fn txfifo_rst(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 31)
    }
}
#[doc = "`CTRL1` register"]
pub struct CTRL1_SPEC;
unsafe impl crate::RegisterSpec for CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x28c0_0000;
}
