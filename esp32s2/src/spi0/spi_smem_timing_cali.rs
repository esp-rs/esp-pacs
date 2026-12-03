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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_smem_timing_clk_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_smem_timing_cali(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn spi_smem_extra_dummy_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_smem_timing_clk_ena(&mut self) -> crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_smem_timing_cali(&mut self) -> crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_TIMING_CALI_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn spi_smem_extra_dummy_cyclelen(
        &mut self,
    ) -> crate::FieldWriter<'_, SPI_SMEM_TIMING_CALI_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_TIMING_CALI_SPEC, 2>>::new(self, 2)
    }
}
#[doc = "`SPI_SMEM_TIMING_CALI` register"]
pub struct SPI_SMEM_TIMING_CALI_SPEC;
unsafe impl crate::RegisterSpec for SPI_SMEM_TIMING_CALI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
