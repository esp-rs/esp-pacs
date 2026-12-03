#[doc = "Register `MODEM_RST_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODEM_RST_CONF` writer"]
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
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn rst_fe_txlogain(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rst_fe_sdm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn rst_wifibb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rst_wifimac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn rst_fe_pwdet_adc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn rst_fe_dac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rst_fe_adc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn rst_fe_ahb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn rst_fe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rst_btmac_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rst_btmac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn rst_btbb_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn rst_btbb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn rst_coex_btmac_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn rst_coex_btmac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn rst_etm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn rst_zbmac_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn rst_zbmac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn rst_modem_ecb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn rst_modem_ccm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn rst_modem_bah(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn rst_modem_sec(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn rst_ble_timer(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rst_data_dump(&self) -> crate::BitReader {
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
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn rst_fe_txlogain(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rst_fe_sdm(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn rst_wifibb(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rst_wifimac(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn rst_fe_pwdet_adc(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn rst_fe_dac(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rst_fe_adc(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn rst_fe_ahb(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn rst_fe(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rst_btmac_apb(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rst_btmac(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn rst_btbb_apb(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn rst_btbb(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn rst_coex_btmac_apb(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn rst_coex_btmac(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn rst_etm(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn rst_zbmac_apb(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn rst_zbmac(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn rst_modem_ecb(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn rst_modem_ccm(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn rst_modem_bah(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn rst_modem_sec(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn rst_ble_timer(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rst_data_dump(&mut self) -> crate::BitWriter<'_, MODEM_RST_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_RST_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`MODEM_RST_CONF` register"]
pub struct MODEM_RST_CONF_SPEC;
unsafe impl crate::RegisterSpec for MODEM_RST_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
