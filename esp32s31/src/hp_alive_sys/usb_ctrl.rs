#[doc = "Register `USB_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USB_CTRL` writer"]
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
    #[doc = "Bit 0 - phy chrgvbus"]
    #[inline(always)]
    pub fn usb_otghs_phy_chrgvbus(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - phy dischrgvbus"]
    #[inline(always)]
    pub fn usb_otghs_phy_dischrgvbus(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - phy dmpulldown"]
    #[inline(always)]
    pub fn usb_otghs_phy_dmpulldown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - phy dppulldown"]
    #[inline(always)]
    pub fn usb_otghs_phy_dppulldown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - phy idpullup"]
    #[inline(always)]
    pub fn usb_otghs_phy_idpullup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - phy chrgvbus"]
    #[inline(always)]
    pub fn usb_otghs_phy_chrgvbus(&mut self) -> crate::BitWriter<'_, USB_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - phy dischrgvbus"]
    #[inline(always)]
    pub fn usb_otghs_phy_dischrgvbus(&mut self) -> crate::BitWriter<'_, USB_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - phy dmpulldown"]
    #[inline(always)]
    pub fn usb_otghs_phy_dmpulldown(&mut self) -> crate::BitWriter<'_, USB_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - phy dppulldown"]
    #[inline(always)]
    pub fn usb_otghs_phy_dppulldown(&mut self) -> crate::BitWriter<'_, USB_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - phy idpullup"]
    #[inline(always)]
    pub fn usb_otghs_phy_idpullup(&mut self) -> crate::BitWriter<'_, USB_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_CTRL_SPEC>>::new(self, 4)
    }
}
#[doc = "`USB_CTRL` register"]
pub struct USB_CTRL_SPEC;
unsafe impl crate::RegisterSpec for USB_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
