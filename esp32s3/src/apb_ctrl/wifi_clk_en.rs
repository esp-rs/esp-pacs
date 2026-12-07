#[doc = "Register `WIFI_CLK_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WIFI_CLK_EN` writer"]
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
    #[doc = "Bit 5 - Set this bit to enable the I2C clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn i2c_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 12 - Unused clock enable bit. ESP-IDF clears it during peripheral clock initialization."]
    #[inline(always)]
    pub fn unused_bit12(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to enable the SD/MMC host clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn sdio_host_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit to enable the RNG clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn rng_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 5 - Set this bit to enable the I2C clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn i2c_clk_en(&mut self) -> crate::BitWriter<'_, WIFI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_CLK_EN_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 12 - Unused clock enable bit. ESP-IDF clears it during peripheral clock initialization."]
    #[inline(always)]
    pub fn unused_bit12(&mut self) -> crate::BitWriter<'_, WIFI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_CLK_EN_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to enable the SD/MMC host clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn sdio_host_clk_en(&mut self) -> crate::BitWriter<'_, WIFI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_CLK_EN_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 15 - Set this bit to enable the RNG clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn rng_clk_en(&mut self) -> crate::BitWriter<'_, WIFI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_CLK_EN_SPEC>>::new(self, 15)
    }
}
#[doc = "`WIFI_CLK_EN` register"]
pub struct WIFI_CLK_EN_SPEC;
unsafe impl crate::RegisterSpec for WIFI_CLK_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xfffc_e030;
}
