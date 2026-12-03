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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn clk_aon_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn clk_pll_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn clk_modem_sec_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn clk_modem_sec_ecb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn clk_modem_sec_ccm_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn clk_modem_sec_bah_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn clk_modem_sec_apb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn clk_modem_sec_ahb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn clk_fe_pwdet_adc_inf_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn clk_fe_dac_inf_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn clk_fe_apb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn clk_fe_adc_inf_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn clk_fe_80m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn clk_fe_40m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn clk_fe_20m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn clk_fe_160m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn clk_etm_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn clk_etm_apb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn clk_data_dump_mem_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn clk_data_dump_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn clk_btmac_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn clk_btmac_ahb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn clk_bt_apb_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn clk_bt_apb_32m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn clk_bt_8m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn clk_bt_80m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn clk_bt_40m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn clk_bt_32m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn clk_bt_16m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn clk_bt_160m_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn clk_ble_timer_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn clk_ble_timer_apb_fo(&self) -> crate::BitReader {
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn clk_aon_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn clk_pll_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn clk_modem_sec_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn clk_modem_sec_ecb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn clk_modem_sec_ccm_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn clk_modem_sec_bah_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn clk_modem_sec_apb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn clk_modem_sec_ahb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn clk_fe_pwdet_adc_inf_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn clk_fe_dac_inf_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn clk_fe_apb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn clk_fe_adc_inf_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn clk_fe_80m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn clk_fe_40m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn clk_fe_20m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn clk_fe_160m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn clk_etm_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn clk_etm_apb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn clk_data_dump_mem_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn clk_data_dump_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn clk_btmac_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn clk_btmac_ahb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn clk_bt_apb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn clk_bt_apb_32m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn clk_bt_8m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn clk_bt_80m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn clk_bt_40m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn clk_bt_32m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn clk_bt_16m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn clk_bt_160m_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn clk_ble_timer_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn clk_ble_timer_apb_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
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
