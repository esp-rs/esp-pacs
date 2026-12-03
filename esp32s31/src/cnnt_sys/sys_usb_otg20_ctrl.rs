#[doc = "Register `SYS_USB_OTG20_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYS_USB_OTG20_CTRL` writer"]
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
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn sys_usb_otg20_utmifs_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn sys_usb_otg20_ulpi_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26"]
    #[inline(always)]
    pub fn sys_usb_otg20_phyref_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn sys_usb_otg20_phyref_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn sys_usb_otg20_phy_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn sys_usb_otg20_ahb_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn sys_usb_otg20_apb_rst_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn sys_usb_otg20_utmifs_clk_en(&mut self) -> crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn sys_usb_otg20_ulpi_clk_en(&mut self) -> crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:26"]
    #[inline(always)]
    pub fn sys_usb_otg20_phyref_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SYS_USB_OTG20_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, SYS_USB_OTG20_CTRL_SPEC, 2>>::new(self, 25)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn sys_usb_otg20_phyref_clk_en(&mut self) -> crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn sys_usb_otg20_phy_rst_en(&mut self) -> crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn sys_usb_otg20_ahb_rst_en(&mut self) -> crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn sys_usb_otg20_apb_rst_en(&mut self) -> crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_USB_OTG20_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`SYS_USB_OTG20_CTRL` register"]
pub struct SYS_USB_OTG20_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SYS_USB_OTG20_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xe080_0000;
}
