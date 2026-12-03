#[doc = "Register `SPI_SMEM_DDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SPI_SMEM_DDR` writer"]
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
    pub fn spi_smem_ddr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_smem_var_dummy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spi_smem_ddr_rdat_swp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spi_smem_ddr_wdat_swp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_smem_ddr_cmd_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:12"]
    #[inline(always)]
    pub fn spi_smem_outminbytelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0xff) as u8)
    }
    #[doc = "Bits 13:20"]
    #[inline(always)]
    pub fn spi_smem_usr_ddr_dqs_thd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0xff) as u8)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn spi_smem_ddr_dqs_loop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn spi_smem_ddr_dqs_loop_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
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
    pub fn spi_smem_ddr_en(&mut self) -> crate::BitWriter<'_, SPI_SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_DDR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_smem_var_dummy(&mut self) -> crate::BitWriter<'_, SPI_SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_DDR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spi_smem_ddr_rdat_swp(&mut self) -> crate::BitWriter<'_, SPI_SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_DDR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spi_smem_ddr_wdat_swp(&mut self) -> crate::BitWriter<'_, SPI_SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_DDR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_smem_ddr_cmd_dis(&mut self) -> crate::BitWriter<'_, SPI_SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_DDR_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:12"]
    #[inline(always)]
    pub fn spi_smem_outminbytelen(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DDR_SPEC, 8> {
        <crate::FieldWriter<'_, SPI_SMEM_DDR_SPEC, 8>>::new(self, 5)
    }
    #[doc = "Bits 13:20"]
    #[inline(always)]
    pub fn spi_smem_usr_ddr_dqs_thd(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DDR_SPEC, 8> {
        <crate::FieldWriter<'_, SPI_SMEM_DDR_SPEC, 8>>::new(self, 13)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn spi_smem_ddr_dqs_loop(&mut self) -> crate::BitWriter<'_, SPI_SMEM_DDR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_DDR_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn spi_smem_ddr_dqs_loop_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DDR_SPEC, 2> {
        <crate::FieldWriter<'_, SPI_SMEM_DDR_SPEC, 2>>::new(self, 22)
    }
}
#[doc = "`SPI_SMEM_DDR` register"]
pub struct SPI_SMEM_DDR_SPEC;
unsafe impl crate::RegisterSpec for SPI_SMEM_DDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
