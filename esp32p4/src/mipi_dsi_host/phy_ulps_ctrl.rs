#[doc = "Register `PHY_ULPS_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PHY_ULPS_CTRL` writer"]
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
    pub fn phy_txrequlpsclk(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn phy_txexitulpsclk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn phy_txrequlpslan(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn phy_txexitulpslan(&self) -> crate::BitReader {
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
    pub fn phy_txrequlpsclk(&mut self) -> crate::BitWriter<'_, PHY_ULPS_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_ULPS_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn phy_txexitulpsclk(&mut self) -> crate::BitWriter<'_, PHY_ULPS_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_ULPS_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn phy_txrequlpslan(&mut self) -> crate::BitWriter<'_, PHY_ULPS_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_ULPS_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn phy_txexitulpslan(&mut self) -> crate::BitWriter<'_, PHY_ULPS_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_ULPS_CTRL_SPEC>>::new(self, 3)
    }
}
#[doc = "`PHY_ULPS_CTRL` register"]
pub struct PHY_ULPS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for PHY_ULPS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
