#[doc = "Register `LP_AONCLKRST_HP_USB_CLKRST_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_HP_USB_CLKRST_CTRL1` writer"]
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
    #[doc = "Bit 0 - usb otg20 adp reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_otg20_adp(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - usb otg20 phy reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_otg20_phy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - usb otg20 reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_otg20(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - usb org11 reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_otg11(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - usb device reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_device(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 28:29 - usb otg20 hs phy src sel. 2'd0: 12m, 2'd1: 25m, 2'd2: pad_hsphy_refclk."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_phyref_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bit 30 - usb otg20 hs phy refclk enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_phyref_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - usb otg20 ulpi clock enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_ulpi_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - usb otg20 adp reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_otg20_adp(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - usb otg20 phy reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_otg20_phy(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - usb otg20 reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_otg20(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - usb org11 reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_otg11(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - usb device reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_usb_device(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 28:29 - usb otg20 hs phy src sel. 2'd0: 12m, 2'd1: 25m, 2'd2: pad_hsphy_refclk."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_phyref_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bit 30 - usb otg20 hs phy refclk enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_phyref_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - usb otg20 ulpi clock enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_ulpi_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_AONCLKRST_HP_USB_CLKRST_CTRL1` register"]
pub struct LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc000_0000;
}
