#[doc = "Register `SPI_SMEM_TIMING_CALI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SPI_SMEM_TIMING_CALI` writer"]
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
    #[doc = "Bit 0 - For sram, the bit is used to enable timing adjust clock for all reading operations."]
    #[inline(always)]
    pub fn spi_smem_timing_clk_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - For sram, the bit is used to enable timing auto-calibration for all reading operations."]
    #[inline(always)]
    pub fn spi_smem_timing_cali(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - For sram, add extra dummy spi clock cycle length for spi clock calibration."]
    #[inline(always)]
    pub fn spi_smem_extra_dummy_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5 - Set this bit to enable DLL for timing calibration in DDR mode when accessed to EXT_RAM."]
    #[inline(always)]
    pub fn spi_smem_dll_timing_cali(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - For sram, the bit is used to enable timing adjust clock for all reading operations."]
    #[inline(always)]
    pub fn spi_smem_timing_clk_ena(&mut self) -> crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - For sram, the bit is used to enable timing auto-calibration for all reading operations."]
    #[inline(always)]
    pub fn spi_smem_timing_cali(&mut self) -> crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4 - For sram, add extra dummy spi clock cycle length for spi clock calibration."]
    #[inline(always)]
    pub fn spi_smem_extra_dummy_cyclelen(
        &mut self,
    ) -> crate::FieldWriter<'_, SPI_SMEM_TIMING_CALI_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_TIMING_CALI_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bit 5 - Set this bit to enable DLL for timing calibration in DDR mode when accessed to EXT_RAM."]
    #[inline(always)]
    pub fn spi_smem_dll_timing_cali(&mut self) -> crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC>>::new(self, 5)
    }
}
#[doc = "`SPI_SMEM_TIMING_CALI` register"]
pub struct SPI_SMEM_TIMING_CALI_SPEC;
unsafe impl crate::RegisterSpec for SPI_SMEM_TIMING_CALI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
