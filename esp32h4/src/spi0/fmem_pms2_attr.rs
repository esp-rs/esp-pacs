#[doc = "Register `FMEM_PMS2_ATTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FMEM_PMS2_ATTR` writer"]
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
    #[doc = "Bit 0 - 1: SPI1 flash PMS section 2 read accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn fmem_pms2_rd_attr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1: SPI1 flash PMS section 2 write accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn fmem_pms2_wr_attr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - SPI1 flash PMS section 2 ECC mode, 1: enable ECC mode. 0: Disable it. The flash PMS section 2 is configured by registers SPI_FMEM_PMS2_ADDR_REG and SPI_FMEM_PMS2_SIZE_REG."]
    #[inline(always)]
    pub fn fmem_pms2_ecc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - 1: SPI1 flash non-secure PMS section 2 read accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn fmem_pms2_nonsecure_rd_attr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1: SPI1 flash non-secure PMS section 2 write accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn fmem_pms2_nonsecure_wr_attr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - SPI1 flash non-secure PMS section 2 ECC mode, 1: enable ECC mode. 0: Disable it. The flash PMS section 2 is configured by registers SPI_FMEM_PMS2_ADDR_REG and SPI_FMEM_PMS2_SIZE_REG."]
    #[inline(always)]
    pub fn fmem_pms2_nonsecure_ecc(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - 1: SPI1 flash PMS section 2 read accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn fmem_pms2_rd_attr(&mut self) -> crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC> {
        <crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1: SPI1 flash PMS section 2 write accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn fmem_pms2_wr_attr(&mut self) -> crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC> {
        <crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - SPI1 flash PMS section 2 ECC mode, 1: enable ECC mode. 0: Disable it. The flash PMS section 2 is configured by registers SPI_FMEM_PMS2_ADDR_REG and SPI_FMEM_PMS2_SIZE_REG."]
    #[inline(always)]
    pub fn fmem_pms2_ecc(&mut self) -> crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC> {
        <crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - 1: SPI1 flash non-secure PMS section 2 read accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn fmem_pms2_nonsecure_rd_attr(&mut self) -> crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC> {
        <crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1: SPI1 flash non-secure PMS section 2 write accessible. 0: Not allowed."]
    #[inline(always)]
    pub fn fmem_pms2_nonsecure_wr_attr(&mut self) -> crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC> {
        <crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - SPI1 flash non-secure PMS section 2 ECC mode, 1: enable ECC mode. 0: Disable it. The flash PMS section 2 is configured by registers SPI_FMEM_PMS2_ADDR_REG and SPI_FMEM_PMS2_SIZE_REG."]
    #[inline(always)]
    pub fn fmem_pms2_nonsecure_ecc(&mut self) -> crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC> {
        <crate::BitWriter<'_, FMEM_PMS2_ATTR_SPEC>>::new(self, 5)
    }
}
#[doc = "`FMEM_PMS2_ATTR` register"]
pub struct FMEM_PMS2_ATTR_SPEC;
unsafe impl crate::RegisterSpec for FMEM_PMS2_ATTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1b;
}
