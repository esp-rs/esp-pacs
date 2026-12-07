#[doc = "Register `POWER_VDD_SPI_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_VDD_SPI_CNTL` writer"]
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
    #[doc = "Bits 18:28 - need_des"]
    #[inline(always)]
    pub fn vdd_spi_pwr_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x07ff) as u16)
    }
    #[doc = "Bits 29:30 - need_des"]
    #[inline(always)]
    pub fn vdd_spi_pwr_sw(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn vdd_spi_pwr_sel_sw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 18:28 - need_des"]
    #[inline(always)]
    pub fn vdd_spi_pwr_wait(&mut self) -> crate::FieldWriter<'_, POWER_VDD_SPI_CNTL_SPEC, 11, u16> {
        <crate::FieldWriter<'_, POWER_VDD_SPI_CNTL_SPEC, 11, u16>>::new(self, 18)
    }
    #[doc = "Bits 29:30 - need_des"]
    #[inline(always)]
    pub fn vdd_spi_pwr_sw(&mut self) -> crate::FieldWriter<'_, POWER_VDD_SPI_CNTL_SPEC, 2> {
        <crate::FieldWriter<'_, POWER_VDD_SPI_CNTL_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn vdd_spi_pwr_sel_sw(&mut self) -> crate::BitWriter<'_, POWER_VDD_SPI_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_VDD_SPI_CNTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`POWER_VDD_SPI_CNTL` register"]
pub struct POWER_VDD_SPI_CNTL_SPEC;
unsafe impl crate::RegisterSpec for POWER_VDD_SPI_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x63fc_0000;
}
