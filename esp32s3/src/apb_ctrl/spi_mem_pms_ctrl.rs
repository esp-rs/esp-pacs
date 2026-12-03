#[doc = "Register `SPI_MEM_PMS_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SPI_MEM_PMS_CTRL` writer"]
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
    #[doc = "Bit 0 - ******* Description ***********"]
    #[inline(always)]
    pub fn spi_mem_reject_int(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:6 - ******* Description ***********"]
    #[inline(always)]
    pub fn spi_mem_reject_cde(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - ******* Description ***********"]
    #[inline(always)]
    pub fn spi_mem_reject_clr(&mut self) -> crate::BitWriter<'_, SPI_MEM_PMS_CTRL_SPEC> {
        <crate::BitWriter<'_, SPI_MEM_PMS_CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`SPI_MEM_PMS_CTRL` register"]
pub struct SPI_MEM_PMS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SPI_MEM_PMS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
