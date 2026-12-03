#[doc = "Register `SLAVE_SPI_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLAVE_SPI_CONFIG` writer"]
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
    pub fn slave_spi_mask_pro(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn slave_spi_mask_app(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn spi_encrypt_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn spi_decrypt_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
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
    pub fn slave_spi_mask_pro(&mut self) -> crate::BitWriter<'_, SLAVE_SPI_CONFIG_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPI_CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn slave_spi_mask_app(&mut self) -> crate::BitWriter<'_, SLAVE_SPI_CONFIG_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPI_CONFIG_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn spi_encrypt_enable(&mut self) -> crate::BitWriter<'_, SLAVE_SPI_CONFIG_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPI_CONFIG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn spi_decrypt_enable(&mut self) -> crate::BitWriter<'_, SLAVE_SPI_CONFIG_SPEC> {
        <crate::BitWriter<'_, SLAVE_SPI_CONFIG_SPEC>>::new(self, 12)
    }
}
#[doc = "`SLAVE_SPI_CONFIG` register"]
pub struct SLAVE_SPI_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for SLAVE_SPI_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
