#[doc = "Register `USBOTG20_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USBOTG20_CTRL` writer"]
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
    #[doc = "Bit 0 - N/A"]
    #[inline(always)]
    pub fn otg_phy_test_done(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:14 - N/A"]
    #[inline(always)]
    pub fn usb_mem_aux_ctrl(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0x3fff) as u16)
    }
    #[doc = "Bit 15 - N/A"]
    #[inline(always)]
    pub fn phy_suspendm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - N/A"]
    #[inline(always)]
    pub fn phy_suspend_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - N/A"]
    #[inline(always)]
    pub fn phy_rstn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - N/A"]
    #[inline(always)]
    pub fn phy_reset_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - N/A"]
    #[inline(always)]
    pub fn phy_pll_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - N/A"]
    #[inline(always)]
    pub fn phy_pll_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - N/A"]
    #[inline(always)]
    pub fn otg_suspendm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - N/A"]
    #[inline(always)]
    pub fn otg_phy_txbitstuff_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - N/A"]
    #[inline(always)]
    pub fn otg_phy_refclk_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - N/A"]
    #[inline(always)]
    pub fn otg_phy_bisten(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 1:14 - N/A"]
    #[inline(always)]
    pub fn usb_mem_aux_ctrl(&mut self) -> crate::FieldWriter<'_, USBOTG20_CTRL_SPEC, 14, u16> {
        <crate::FieldWriter<'_, USBOTG20_CTRL_SPEC, 14, u16>>::new(self, 1)
    }
    #[doc = "Bit 15 - N/A"]
    #[inline(always)]
    pub fn phy_suspendm(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - N/A"]
    #[inline(always)]
    pub fn phy_suspend_force_en(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - N/A"]
    #[inline(always)]
    pub fn phy_rstn(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - N/A"]
    #[inline(always)]
    pub fn phy_reset_force_en(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - N/A"]
    #[inline(always)]
    pub fn phy_pll_force_en(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - N/A"]
    #[inline(always)]
    pub fn phy_pll_en(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - N/A"]
    #[inline(always)]
    pub fn otg_suspendm(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - N/A"]
    #[inline(always)]
    pub fn otg_phy_txbitstuff_en(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - N/A"]
    #[inline(always)]
    pub fn otg_phy_refclk_mode(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - N/A"]
    #[inline(always)]
    pub fn otg_phy_bisten(&mut self) -> crate::BitWriter<'_, USBOTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, USBOTG20_CTRL_SPEC>>::new(self, 24)
    }
}
#[doc = "`USBOTG20_CTRL` register"]
pub struct USBOTG20_CTRL_SPEC;
unsafe impl crate::RegisterSpec for USBOTG20_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0082_2640;
}
