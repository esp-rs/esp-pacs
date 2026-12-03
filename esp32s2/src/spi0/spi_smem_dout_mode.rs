#[doc = "Register `SPI_SMEM_DOUT_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SPI_SMEM_DOUT_MODE` writer"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn spi_smem_dout0_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn spi_smem_dout1_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8"]
    #[inline(always)]
    pub fn spi_smem_dout2_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11"]
    #[inline(always)]
    pub fn spi_smem_dout3_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn spi_smem_dout4_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 15:17"]
    #[inline(always)]
    pub fn spi_smem_dout5_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:20"]
    #[inline(always)]
    pub fn spi_smem_dout6_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bits 21:23"]
    #[inline(always)]
    pub fn spi_smem_dout7_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 7) as u8)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn spi_smem_douts_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn spi_smem_dout0_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn spi_smem_dout1_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:8"]
    #[inline(always)]
    pub fn spi_smem_dout2_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:11"]
    #[inline(always)]
    pub fn spi_smem_dout3_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3>>::new(self, 9)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn spi_smem_dout4_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bits 15:17"]
    #[inline(always)]
    pub fn spi_smem_dout5_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3>>::new(self, 15)
    }
    #[doc = "Bits 18:20"]
    #[inline(always)]
    pub fn spi_smem_dout6_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3>>::new(self, 18)
    }
    #[doc = "Bits 21:23"]
    #[inline(always)]
    pub fn spi_smem_dout7_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3>>::new(self, 21)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn spi_smem_douts_mode(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SPI_SMEM_DOUT_MODE_SPEC, 3>>::new(self, 24)
    }
}
#[doc = "`SPI_SMEM_DOUT_MODE` register"]
pub struct SPI_SMEM_DOUT_MODE_SPEC;
unsafe impl crate::RegisterSpec for SPI_SMEM_DOUT_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
