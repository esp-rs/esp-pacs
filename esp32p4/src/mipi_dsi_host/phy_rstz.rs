#[doc = "Register `PHY_RSTZ` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PHY_RSTZ` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn phy_shutdownz(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn phy_rstz(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn phy_enableclk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn phy_forcepll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn phy_shutdownz(&mut self) -> crate::BitWriter<'_, PHY_RSTZ_SPEC> {
        <crate::BitWriter<'_, PHY_RSTZ_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn phy_rstz(&mut self) -> crate::BitWriter<'_, PHY_RSTZ_SPEC> {
        <crate::BitWriter<'_, PHY_RSTZ_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn phy_enableclk(&mut self) -> crate::BitWriter<'_, PHY_RSTZ_SPEC> {
        <crate::BitWriter<'_, PHY_RSTZ_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn phy_forcepll(&mut self) -> crate::BitWriter<'_, PHY_RSTZ_SPEC> {
        <crate::BitWriter<'_, PHY_RSTZ_SPEC>>::new(self, 3)
    }
}
#[doc = "`PHY_RSTZ` register"]
pub struct PHY_RSTZ_SPEC;
unsafe impl crate::RegisterSpec for PHY_RSTZ_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
