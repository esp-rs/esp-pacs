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
#[doc = "usb otg20 hs phy src sel. 2'd0: 12m, 2'd1: 25m, 2'd2: pad_hsphy_refclk.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum USB_PHY_REF_CLK_SRC {
    #[doc = "0: PLL_F12M_CLK."]
    PllF12m = 0,
    #[doc = "1: PLL_F25M_CLK."]
    PllF25m = 1,
    #[doc = "2: PAD_USB_HSPHY_REFCLK."]
    Pad     = 2,
}
impl From<USB_PHY_REF_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: USB_PHY_REF_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for USB_PHY_REF_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for USB_PHY_REF_CLK_SRC {}
impl crate::FieldReader<USB_PHY_REF_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<USB_PHY_REF_CLK_SRC> {
        match self.bits {
            0 => Some(USB_PHY_REF_CLK_SRC::PllF12m),
            1 => Some(USB_PHY_REF_CLK_SRC::PllF25m),
            2 => Some(USB_PHY_REF_CLK_SRC::Pad),
            _ => None,
        }
    }
    #[doc = "PLL_F12M_CLK."]
    #[inline(always)]
    pub fn is_pll_f12m(&self) -> bool {
        *self == USB_PHY_REF_CLK_SRC::PllF12m
    }
    #[doc = "PLL_F25M_CLK."]
    #[inline(always)]
    pub fn is_pll_f25m(&self) -> bool {
        *self == USB_PHY_REF_CLK_SRC::PllF25m
    }
    #[doc = "PAD_USB_HSPHY_REFCLK."]
    #[inline(always)]
    pub fn is_pad(&self) -> bool {
        *self == USB_PHY_REF_CLK_SRC::Pad
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, USB_PHY_REF_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "PLL_F12M_CLK."]
    #[inline(always)]
    pub fn pll_f12m(self) -> &'a mut REG::W {
        self.variant(USB_PHY_REF_CLK_SRC::PllF12m)
    }
    #[doc = "PLL_F25M_CLK."]
    #[inline(always)]
    pub fn pll_f25m(self) -> &'a mut REG::W {
        self.variant(USB_PHY_REF_CLK_SRC::PllF25m)
    }
    #[doc = "PAD_USB_HSPHY_REFCLK."]
    #[inline(always)]
    pub fn pad(self) -> &'a mut REG::W {
        self.variant(USB_PHY_REF_CLK_SRC::Pad)
    }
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
    pub fn lp_aonclkrst_usb_otg20_phyref_clk_src_sel(
        &self,
    ) -> crate::FieldReader<USB_PHY_REF_CLK_SRC> {
        <crate::FieldReader<USB_PHY_REF_CLK_SRC>>::new(((self.bits >> 28) & 3) as u8)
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
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC, 2, USB_PHY_REF_CLK_SRC> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC, 2, USB_PHY_REF_CLK_SRC>>::new(
            self, 28,
        )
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
