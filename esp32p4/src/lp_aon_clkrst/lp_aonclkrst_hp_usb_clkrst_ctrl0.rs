#[doc = "Register `LP_AONCLKRST_HP_USB_CLKRST_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_HP_USB_CLKRST_CTRL0` writer"]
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
    #[doc = "Bit 0 - unused."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_sleep_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - unused."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_bk_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - unused."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg11_sleep_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - unused."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg11_bk_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - usb otg11 fs phy clock enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg11_48m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - usb device fs phy clock enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_device_48m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:13 - usb 480m to 25m divide number."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_48m_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0xff) as u8)
    }
    #[doc = "Bits 14:21 - usb 500m to 25m divide number."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_25m_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bits 22:29 - usb 480m to 12m divide number."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_12m_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - unused."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_sleep_mode(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - unused."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg20_bk_sys_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - unused."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg11_sleep_mode(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - unused."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg11_bk_sys_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - usb otg11 fs phy clock enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_otg11_48m_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - usb device fs phy clock enable."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_device_48m_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:13 - usb 480m to 25m divide number."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_48m_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC, 8>>::new(self, 6)
    }
    #[doc = "Bits 14:21 - usb 500m to 25m divide number."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_25m_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC, 8>>::new(self, 14)
    }
    #[doc = "Bits 22:29 - usb 480m to 12m divide number."]
    #[inline(always)]
    pub fn lp_aonclkrst_usb_12m_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC, 8>>::new(self, 22)
    }
}
#[doc = "`LP_AONCLKRST_HP_USB_CLKRST_CTRL0` register"]
pub struct LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x09c4_c27a;
}
