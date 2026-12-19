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
    #[doc = "Bit 0 - Reset the Wi-Fi baseband."]
    #[inline(always)]
    pub fn wifibb_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reset the RF front end."]
    #[inline(always)]
    pub fn fe_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reset the Bluetooth baseband."]
    #[inline(always)]
    pub fn btbb_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reset the Bluetooth MAC."]
    #[inline(always)]
    pub fn btmac_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 9 - Reset the Bluetooth MAC controller."]
    #[inline(always)]
    pub fn rw_btmac_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11 - Reset the Bluetooth MAC registers."]
    #[inline(always)]
    pub fn rw_btmac_reg_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13 - Reset the Bluetooth baseband registers."]
    #[inline(always)]
    pub fn btbb_reg_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reset the Wi-Fi baseband."]
    #[inline(always)]
    pub fn wifibb_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reset the RF front end."]
    #[inline(always)]
    pub fn fe_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reset the Bluetooth baseband."]
    #[inline(always)]
    pub fn btbb_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Reset the Bluetooth MAC."]
    #[inline(always)]
    pub fn btmac_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 9 - Reset the Bluetooth MAC controller."]
    #[inline(always)]
    pub fn rw_btmac_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 11 - Reset the Bluetooth MAC registers."]
    #[inline(always)]
    pub fn rw_btmac_reg_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 13 - Reset the Bluetooth baseband registers."]
    #[inline(always)]
    pub fn btbb_reg_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 13)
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
