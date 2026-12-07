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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn wifi_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn wifi_bt_common(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 4 - Set the bit to enable the clock of SDIO module. Clear the bit to disable the clock of SDIO module."]
    #[inline(always)]
    pub fn sdio_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn bt_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bit 13 - Set the bit to enable the clock of SD/MMC module. Clear the bit to disable the clock of SD/MMC module."]
    #[inline(always)]
    pub fn sdio_host_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Set the bit to enable the clock of Ethernet MAC module. Clear the bit to disable the clock of Ethernet MAC module."]
    #[inline(always)]
    pub fn emac_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Set the bit to enable the clock of RNG module. Clear the bit to disable the clock of RNG module."]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn wifi_en(&mut self) -> crate::FieldWriter<'_, WIFI_CLK_EN_SPEC, 3> {
        <crate::FieldWriter<'_, WIFI_CLK_EN_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn wifi_bt_common(&mut self) -> crate::FieldWriter<'_, WIFI_CLK_EN_SPEC, 6> {
        <crate::FieldWriter<'_, WIFI_CLK_EN_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bit 4 - Set the bit to enable the clock of SDIO module. Clear the bit to disable the clock of SDIO module."]
    #[inline(always)]
    pub fn sdio_clk_en(&mut self) -> crate::BitWriter<'_, WIFI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_CLK_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn bt_en(&mut self) -> crate::FieldWriter<'_, WIFI_CLK_EN_SPEC, 3> {
        <crate::FieldWriter<'_, WIFI_CLK_EN_SPEC, 3>>::new(self, 11)
    }
    #[doc = "Bit 13 - Set the bit to enable the clock of SD/MMC module. Clear the bit to disable the clock of SD/MMC module."]
    #[inline(always)]
    pub fn sdio_host_clk_en(&mut self) -> crate::BitWriter<'_, WIFI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_CLK_EN_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Set the bit to enable the clock of Ethernet MAC module. Clear the bit to disable the clock of Ethernet MAC module."]
    #[inline(always)]
    pub fn emac_clk_en(&mut self) -> crate::BitWriter<'_, WIFI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_CLK_EN_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set the bit to enable the clock of RNG module. Clear the bit to disable the clock of RNG module."]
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
