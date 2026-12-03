#[doc = "Register `CTRL_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL_CFG` writer"]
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
    pub fn hw_auto_ack_tx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn hw_enhance_ack_tx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn hw_auto_ack_rx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn dis_ifs_control(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pan_coordinator(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn promiscuous_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn dis_frame_version_rsv_filter(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn autopend_enhance(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tx_wait_ack_timeout_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn filter_enhance(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rx_filter_multipan_cross_check(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn coex_arb_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn bit_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn no_rss_trk_enb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn force_rx_enb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn rx_done_trigger_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn mac_inf0_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn mac_inf1_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn mac_inf2_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn mac_inf3_enable(&self) -> crate::BitReader {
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
    pub fn hw_auto_ack_tx_en(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn hw_enhance_ack_tx_en(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn hw_auto_ack_rx_en(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn dis_ifs_control(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pan_coordinator(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn promiscuous_mode(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn dis_frame_version_rsv_filter(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn autopend_enhance(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tx_wait_ack_timeout_en(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn filter_enhance(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rx_filter_multipan_cross_check(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn coex_arb_delay(&mut self) -> crate::FieldWriter<'_, CTRL_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, CTRL_CFG_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn bit_order(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn no_rss_trk_enb(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn force_rx_enb(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn rx_done_trigger_idle(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn mac_inf0_enable(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn mac_inf1_enable(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn mac_inf2_enable(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn mac_inf3_enable(&mut self) -> crate::BitWriter<'_, CTRL_CFG_SPEC> {
        <crate::BitWriter<'_, CTRL_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`CTRL_CFG` register"]
pub struct CTRL_CFG_SPEC;
unsafe impl crate::RegisterSpec for CTRL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
