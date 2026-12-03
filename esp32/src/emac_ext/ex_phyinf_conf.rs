#[doc = "Register `EX_PHYINF_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EX_PHYINF_CONF` writer"]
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
    pub fn int_revmii_rx_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ext_revmii_rx_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn sbd_flowctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:7"]
    #[inline(always)]
    pub fn core_phy_addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn revmii_phy_addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 13:15"]
    #[inline(always)]
    pub fn phy_intf_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ss_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn sbd_clk_gating_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn pmt_ctrl_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn scr_smi_dly_rx_sync(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn tx_err_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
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
    pub fn int_revmii_rx_clk_sel(&mut self) -> crate::BitWriter<'_, EX_PHYINF_CONF_SPEC> {
        <crate::BitWriter<'_, EX_PHYINF_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ext_revmii_rx_clk_sel(&mut self) -> crate::BitWriter<'_, EX_PHYINF_CONF_SPEC> {
        <crate::BitWriter<'_, EX_PHYINF_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn sbd_flowctrl(&mut self) -> crate::BitWriter<'_, EX_PHYINF_CONF_SPEC> {
        <crate::BitWriter<'_, EX_PHYINF_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:7"]
    #[inline(always)]
    pub fn core_phy_addr(&mut self) -> crate::FieldWriter<'_, EX_PHYINF_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, EX_PHYINF_CONF_SPEC, 5>>::new(self, 3)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn revmii_phy_addr(&mut self) -> crate::FieldWriter<'_, EX_PHYINF_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, EX_PHYINF_CONF_SPEC, 5>>::new(self, 8)
    }
    #[doc = "Bits 13:15"]
    #[inline(always)]
    pub fn phy_intf_sel(&mut self) -> crate::FieldWriter<'_, EX_PHYINF_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, EX_PHYINF_CONF_SPEC, 3>>::new(self, 13)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ss_mode(&mut self) -> crate::BitWriter<'_, EX_PHYINF_CONF_SPEC> {
        <crate::BitWriter<'_, EX_PHYINF_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn sbd_clk_gating_en(&mut self) -> crate::BitWriter<'_, EX_PHYINF_CONF_SPEC> {
        <crate::BitWriter<'_, EX_PHYINF_CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn pmt_ctrl_en(&mut self) -> crate::BitWriter<'_, EX_PHYINF_CONF_SPEC> {
        <crate::BitWriter<'_, EX_PHYINF_CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn scr_smi_dly_rx_sync(&mut self) -> crate::BitWriter<'_, EX_PHYINF_CONF_SPEC> {
        <crate::BitWriter<'_, EX_PHYINF_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn tx_err_out_en(&mut self) -> crate::BitWriter<'_, EX_PHYINF_CONF_SPEC> {
        <crate::BitWriter<'_, EX_PHYINF_CONF_SPEC>>::new(self, 20)
    }
}
#[doc = "`EX_PHYINF_CONF` register"]
pub struct EX_PHYINF_CONF_SPEC;
unsafe impl crate::RegisterSpec for EX_PHYINF_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
