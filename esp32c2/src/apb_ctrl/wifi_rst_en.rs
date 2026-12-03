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
    #[doc = "Bit 0 - Set this bit to reset Wi-Fi baseband. Clear the bit to release Wi-Fi baseband."]
    #[inline(always)]
    pub fn wifibb_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to reset RF frontend. Clear the bit to release RF frontend."]
    #[inline(always)]
    pub fn fe_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 27 - Set this bit to reset BLE RPA module. Clear the bit to release BLE RPA module."]
    #[inline(always)]
    pub fn ble_rpa_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to reset Wi-Fi baseband. Clear the bit to release Wi-Fi baseband."]
    #[inline(always)]
    pub fn wifibb_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset RF frontend. Clear the bit to release RF frontend."]
    #[inline(always)]
    pub fn fe_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 27 - Set this bit to reset BLE RPA module. Clear the bit to release BLE RPA module."]
    #[inline(always)]
    pub fn ble_rpa_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 27)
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
