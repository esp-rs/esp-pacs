#[doc = "Register `PSRAM_FLASH_ADDR_INTERCHANGE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PSRAM_FLASH_ADDR_INTERCHANGE` writer"]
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
    #[doc = "Bit 0 - Set 1 to enable addr interchange between psram and flash in axi matrix when hp cpu access through cache"]
    #[inline(always)]
    pub fn cpu(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to enable addr interchange between psram and flash in axi matrix when dma device access, lp core access and hp core access through ahb"]
    #[inline(always)]
    pub fn dma(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to enable addr interchange between psram and flash in axi matrix when hp cpu access through cache"]
    #[inline(always)]
    pub fn cpu(&mut self) -> crate::BitWriter<'_, PSRAM_FLASH_ADDR_INTERCHANGE_SPEC> {
        <crate::BitWriter<'_, PSRAM_FLASH_ADDR_INTERCHANGE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to enable addr interchange between psram and flash in axi matrix when dma device access, lp core access and hp core access through ahb"]
    #[inline(always)]
    pub fn dma(&mut self) -> crate::BitWriter<'_, PSRAM_FLASH_ADDR_INTERCHANGE_SPEC> {
        <crate::BitWriter<'_, PSRAM_FLASH_ADDR_INTERCHANGE_SPEC>>::new(self, 1)
    }
}
#[doc = "`PSRAM_FLASH_ADDR_INTERCHANGE` register"]
pub struct PSRAM_FLASH_ADDR_INTERCHANGE_SPEC;
unsafe impl crate::RegisterSpec for PSRAM_FLASH_ADDR_INTERCHANGE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
