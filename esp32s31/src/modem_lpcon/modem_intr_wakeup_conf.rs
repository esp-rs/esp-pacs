#[doc = "Register `MODEM_INTR_WAKEUP_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODEM_INTR_WAKEUP_CONF` writer"]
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
    pub fn wifi_mac_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn wifi_mac_nmi_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn wifi_pwr_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn wifi_bb_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn bt_mac_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn bt_bb_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn bt_bb_nmi_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn lp_timer_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn coex_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn ble_timer_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn ble_sec_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn i2c_mst_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn zb_mac_intr_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn bt_mac_int1_wakeup_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn wifi_mac_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn wifi_mac_nmi_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn wifi_pwr_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn wifi_bb_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn bt_mac_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn bt_bb_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn bt_bb_nmi_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn lp_timer_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn coex_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn ble_timer_intr_wakeup_en(
        &mut self,
    ) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn ble_sec_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn i2c_mst_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn zb_mac_intr_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn bt_mac_int1_wakeup_en(&mut self) -> crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_INTR_WAKEUP_CONF_SPEC>>::new(self, 13)
    }
}
#[doc = "`MODEM_INTR_WAKEUP_CONF` register"]
pub struct MODEM_INTR_WAKEUP_CONF_SPEC;
unsafe impl crate::RegisterSpec for MODEM_INTR_WAKEUP_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3fff;
}
