#[doc = "Register `CLK_CONF_FORCE_ON` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_CONF_FORCE_ON` writer"]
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
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn clk_etm_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn clk_zb_apb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn clk_zb_mac_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn clk_modem_sec_ecb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn clk_modem_sec_ccm_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn clk_modem_sec_bah_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn clk_modem_sec_apb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn clk_modem_sec_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn clk_ble_timer_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn clk_data_dump_fo(&self) -> crate::BitReader {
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
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn clk_etm_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn clk_zb_apb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn clk_zb_mac_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn clk_modem_sec_ecb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn clk_modem_sec_ccm_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn clk_modem_sec_bah_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn clk_modem_sec_apb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn clk_modem_sec_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn clk_ble_timer_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn clk_data_dump_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 31)
    }
}
#[doc = "`CLK_CONF_FORCE_ON` register"]
pub struct CLK_CONF_FORCE_ON_SPEC;
unsafe impl crate::RegisterSpec for CLK_CONF_FORCE_ON_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
