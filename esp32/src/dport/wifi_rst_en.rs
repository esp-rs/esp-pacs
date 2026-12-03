#[doc = "Register `WIFI_RST_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WIFI_RST_EN` writer"]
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
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to reset SDIO module. Clear the bit to release SDIO module."]
    #[inline(always)]
    pub fn sdio_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to reset SD/MMC module. Clear the bit to release SD/MMC module."]
    #[inline(always)]
    pub fn sdio_host_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to reset Ethernet MAC module. Clear the bit to release Ethernet MAC module."]
    #[inline(always)]
    pub fn emac_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 5 - Set this bit to reset SDIO module. Clear the bit to release SDIO module."]
    #[inline(always)]
    pub fn sdio_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to reset SD/MMC module. Clear the bit to release SD/MMC module."]
    #[inline(always)]
    pub fn sdio_host_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to reset Ethernet MAC module. Clear the bit to release Ethernet MAC module."]
    #[inline(always)]
    pub fn emac_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 7)
    }
}
#[doc = "`WIFI_RST_EN` register"]
pub struct WIFI_RST_EN_SPEC;
unsafe impl crate::RegisterSpec for WIFI_RST_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
