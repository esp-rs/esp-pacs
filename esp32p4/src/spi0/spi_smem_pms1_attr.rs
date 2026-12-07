#[doc = "Register `SPI_SMEM_PMS1_ATTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SPI_SMEM_PMS1_ATTR` writer"]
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
    #[doc = "Bit 0 - 1: SPI1 external RAM PMS section 1 read accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn spi_smem_pms1_rd_attr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1: SPI1 external RAM PMS section 1 write accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn spi_smem_pms1_wr_attr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - SPI1 external RAM PMS section 1 ECC mode, 1: enable ECC mode. 0: Disable it. The external RAM PMS section 1 is configured by registers SPI_SMEM_PMS1_ADDR_REG and SPI_SMEM_PMS1_SIZE_REG."]
    #[inline(always)]
    pub fn spi_smem_pms1_ecc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - 1: SPI1 external RAM non-secure PMS section 1 read accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn spi_smem_pms1_nonsecure_rd_attr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1: SPI1 external RAM non-secure PMS section 1 write accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn spi_smem_pms1_nonsecure_wr_attr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - SPI1 external RAM non-secure PMS section 1 ECC mode, 1: enable ECC mode. 0: Disable it. The external RAM PMS section 1 is configured by registers SPI_SMEM_PMS1_ADDR_REG and SPI_SMEM_PMS1_SIZE_REG."]
    #[inline(always)]
    pub fn spi_smem_pms1_nonsecure_ecc(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - 1: SPI1 external RAM PMS section 1 read accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn spi_smem_pms1_rd_attr(&mut self) -> crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1: SPI1 external RAM PMS section 1 write accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn spi_smem_pms1_wr_attr(&mut self) -> crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - SPI1 external RAM PMS section 1 ECC mode, 1: enable ECC mode. 0: Disable it. The external RAM PMS section 1 is configured by registers SPI_SMEM_PMS1_ADDR_REG and SPI_SMEM_PMS1_SIZE_REG."]
    #[inline(always)]
    pub fn spi_smem_pms1_ecc(&mut self) -> crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - 1: SPI1 external RAM non-secure PMS section 1 read accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn spi_smem_pms1_nonsecure_rd_attr(
        &mut self,
    ) -> crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1: SPI1 external RAM non-secure PMS section 1 write accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn spi_smem_pms1_nonsecure_wr_attr(
        &mut self,
    ) -> crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - SPI1 external RAM non-secure PMS section 1 ECC mode, 1: enable ECC mode. 0: Disable it. The external RAM PMS section 1 is configured by registers SPI_SMEM_PMS1_ADDR_REG and SPI_SMEM_PMS1_SIZE_REG."]
    #[inline(always)]
    pub fn spi_smem_pms1_nonsecure_ecc(&mut self) -> crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC> {
        <crate::BitWriter<'_, SPI_SMEM_PMS1_ATTR_SPEC>>::new(self, 5)
    }
}
#[doc = "`SPI_SMEM_PMS1_ATTR` register"]
pub struct SPI_SMEM_PMS1_ATTR_SPEC;
unsafe impl crate::RegisterSpec for SPI_SMEM_PMS1_ATTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1b;
}
