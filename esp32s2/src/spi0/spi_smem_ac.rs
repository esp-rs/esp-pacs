#[doc = "Register `SPI_SMEM_AC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SPI_SMEM_AC` writer"]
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
    pub fn spi_smem_cs_setup(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_smem_cs_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:14"]
    #[inline(always)]
    pub fn spi_smem_cs_setup_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x1fff) as u16)
    }
    #[doc = "Bits 15:27"]
    #[inline(always)]
    pub fn spi_smem_cs_hold_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 15) & 0x1fff) as u16)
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
    pub fn spi_smem_cs_setup(&mut self) -> crate::BitWriter<'_, SPI_SMEM_AC_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_AC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_smem_cs_hold(&mut self) -> crate::BitWriter<'_, SPI_SMEM_AC_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_AC_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:14"]
    #[inline(always)]
    pub fn spi_smem_cs_setup_time(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_AC_SPEC, 13, u16> {
        <crate::FieldWriter<'_, SPI_SMEM_AC_SPEC, 13, u16>>::new(self, 2)
    }
    #[doc = "Bits 15:27"]
    #[inline(always)]
    pub fn spi_smem_cs_hold_time(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_AC_SPEC, 13, u16> {
        <crate::FieldWriter<'_, SPI_SMEM_AC_SPEC, 13, u16>>::new(self, 15)
    }
}
#[doc = "`SPI_SMEM_AC` register"]
pub struct SPI_SMEM_AC_SPEC;
unsafe impl crate::RegisterSpec for SPI_SMEM_AC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
