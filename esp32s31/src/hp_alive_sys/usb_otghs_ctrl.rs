#[doc = "Register `USB_OTGHS_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USB_OTGHS_CTRL` writer"]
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
    #[doc = "Bit 0 - Set this bit as 1 to force use reg_usb_otghs_phy_pll_en"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_pll_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - pll_en for phy inf"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_pll_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit as 1 to force use reg_usb_otghs_phy_suspendm"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_suspendm_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - phy suspendm"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_suspendm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit as 1 to force use reg_usb_otghs_phy_reset"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_reset_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - phy reset"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - phy txbitstuff_en"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_txbitstuff_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - phy otg_suspendm"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_otg_suspendm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - phy refclk_mode"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_refclk_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - usb otghs core ss_scaledown_mode"]
    #[inline(always)]
    pub fn reg_usb_otghs_core_ss_scaledown_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - phy self_test"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_self_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - phy test_bist"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_test_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - phy dto"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_dto(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit as 1 to force use reg_usb_otghs_phy_pll_en"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_pll_force_en(&mut self) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - pll_en for phy inf"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_pll_en(&mut self) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit as 1 to force use reg_usb_otghs_phy_suspendm"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_suspendm_force_en(
        &mut self,
    ) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - phy suspendm"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_suspendm(&mut self) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit as 1 to force use reg_usb_otghs_phy_reset"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_reset_force_en(
        &mut self,
    ) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - phy reset"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_reset(&mut self) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - phy txbitstuff_en"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_txbitstuff_en(&mut self) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - phy otg_suspendm"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_otg_suspendm(&mut self) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - phy refclk_mode"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_refclk_mode(&mut self) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:10 - usb otghs core ss_scaledown_mode"]
    #[inline(always)]
    pub fn reg_usb_otghs_core_ss_scaledown_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, USB_OTGHS_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, USB_OTGHS_CTRL_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bit 11 - phy self_test"]
    #[inline(always)]
    pub fn reg_usb_otghs_phy_self_test(&mut self) -> crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_OTGHS_CTRL_SPEC>>::new(self, 11)
    }
}
#[doc = "`USB_OTGHS_CTRL` register"]
pub struct USB_OTGHS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for USB_OTGHS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0104;
}
