#[doc = "Register `SPI_SMEM_DIN_HEX_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SPI_SMEM_DIN_HEX_NUM` writer"]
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
    #[doc = "Bits 0:1 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din08_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din09_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din10_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din11_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din12_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din13_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din14_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din15_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_dins_hex_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din08_num(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din09_num(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din10_num(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din11_num(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din12_num(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din13_num(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din14_num(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_din15_num(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - the input signals are delayed by system clock cycles, 0: delayed by 1 cycle, 1: delayed by 2 cycles,..."]
    #[inline(always)]
    pub fn spi_smem_dins_hex_num(
        &mut self,
    ) -> crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`SPI_SMEM_DIN_HEX_NUM` register"]
pub struct SPI_SMEM_DIN_HEX_NUM_SPEC;
unsafe impl crate::RegisterSpec for SPI_SMEM_DIN_HEX_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
