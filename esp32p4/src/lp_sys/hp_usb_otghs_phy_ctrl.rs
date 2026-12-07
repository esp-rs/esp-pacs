#[doc = "Register `HP_USB_OTGHS_PHY_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_USB_OTGHS_PHY_CTRL` writer"]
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
    #[doc = "Bit 0 - Set this bit to pull up USB OTG2.0 PHY id"]
    #[inline(always)]
    pub fn hp_utmiotg_idpullup(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to pull down USB OTG2.0 PHY dp"]
    #[inline(always)]
    pub fn hp_utmiotg_dppulldown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to pull down USB OTG2.0 PHY dm"]
    #[inline(always)]
    pub fn hp_utmiotg_dmpulldown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to charge USB OTG2.0 PHY vbus"]
    #[inline(always)]
    pub fn hp_utmisrp_chrgvbus(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to discharge USB OTG2.0 PHY vbus"]
    #[inline(always)]
    pub fn hp_utmisrp_dischrgvbus(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set this bit to pull up USB OTG2.0 PHY id"]
    #[inline(always)]
    pub fn hp_utmiotg_idpullup(&mut self) -> crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to pull down USB OTG2.0 PHY dp"]
    #[inline(always)]
    pub fn hp_utmiotg_dppulldown(&mut self) -> crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to pull down USB OTG2.0 PHY dm"]
    #[inline(always)]
    pub fn hp_utmiotg_dmpulldown(&mut self) -> crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to charge USB OTG2.0 PHY vbus"]
    #[inline(always)]
    pub fn hp_utmisrp_chrgvbus(&mut self) -> crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to discharge USB OTG2.0 PHY vbus"]
    #[inline(always)]
    pub fn hp_utmisrp_dischrgvbus(&mut self) -> crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_USB_OTGHS_PHY_CTRL_SPEC>>::new(self, 4)
    }
}
#[doc = "`HP_USB_OTGHS_PHY_CTRL` register"]
pub struct HP_USB_OTGHS_PHY_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HP_USB_OTGHS_PHY_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07;
}
