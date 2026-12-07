#[doc = "Register `USB_OTGHS_PHY_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Todo"]
    #[inline(always)]
    pub fn usb_soft_reset_actv_pdomain(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Todo"]
    #[inline(always)]
    pub fn utmisrp_sessend(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Todo"]
    #[inline(always)]
    pub fn utmiotg_vbusvalid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Todo"]
    #[inline(always)]
    pub fn utmisrp_bvalid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Todo"]
    #[inline(always)]
    pub fn utmisrp_sessvalid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
#[doc = "`USB_OTGHS_PHY_ST` register"]
pub struct USB_OTGHS_PHY_ST_SPEC;
unsafe impl crate::RegisterSpec for USB_OTGHS_PHY_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
