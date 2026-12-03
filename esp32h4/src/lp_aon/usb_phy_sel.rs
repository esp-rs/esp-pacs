#[doc = "Register `USB_PHY_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USB_PHY_SEL` writer"]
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
    #[doc = "Bit 0 - 0: the control bit of efuse will determine whether to exchange usb0/1_phy,1: LP_AON_SW_USB_PHY_SEL will determine whether to exchange usb0/1_phy"]
    #[inline(always)]
    pub fn sw_hw_usb_phy_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - when LP_AON_SW_HW_USB_PHY_SEL is configured as 1 , a register value of 0 means no swapping the phy"]
    #[inline(always)]
    pub fn sw_usb_phy_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 0: the control bit of efuse will determine whether to exchange usb0/1_phy,1: LP_AON_SW_USB_PHY_SEL will determine whether to exchange usb0/1_phy"]
    #[inline(always)]
    pub fn sw_hw_usb_phy_sel(&mut self) -> crate::BitWriter<'_, USB_PHY_SEL_SPEC> {
        <crate::BitWriter<'_, USB_PHY_SEL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - when LP_AON_SW_HW_USB_PHY_SEL is configured as 1 , a register value of 0 means no swapping the phy"]
    #[inline(always)]
    pub fn sw_usb_phy_sel(&mut self) -> crate::BitWriter<'_, USB_PHY_SEL_SPEC> {
        <crate::BitWriter<'_, USB_PHY_SEL_SPEC>>::new(self, 1)
    }
}
#[doc = "`USB_PHY_SEL` register"]
pub struct USB_PHY_SEL_SPEC;
unsafe impl crate::RegisterSpec for USB_PHY_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
