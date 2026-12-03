#[doc = "Register `PHY_HS_LOOPBACK_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PHY_HS_LOOPBACK_CTRL` writer"]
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
    #[doc = "Bits 0:7 - txdatahs_1 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txdatahs_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - txrequestdatahs_1 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txrequestdatahs_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - basedir_1 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_basedir_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 16:23 - txdatahs_0 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txdatahs_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - txrequestdatahs_0 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txrequestdatahs_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - basedir_0 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_basedir_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 27 - txrequesthsclk when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txrequesthsclk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 29 - dsi phy hs_loopback test check done"]
    #[inline(always)]
    pub fn phy_hs_loopback_check_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - dsi phy hs_loopback ctrl en"]
    #[inline(always)]
    pub fn phy_hs_loopback_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - result of dsi phy hs_loopback test"]
    #[inline(always)]
    pub fn phy_hs_loopback_ok(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - txdatahs_1 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txdatahs_1(&mut self) -> crate::FieldWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - txrequestdatahs_1 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txrequestdatahs_1(&mut self) -> crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - basedir_1 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_basedir_1(&mut self) -> crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 16:23 - txdatahs_0 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txdatahs_0(&mut self) -> crate::FieldWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - txrequestdatahs_0 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txrequestdatahs_0(&mut self) -> crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - basedir_0 ctrl when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_basedir_0(&mut self) -> crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 27 - txrequesthsclk when enable dsi phy hs_loopback_test"]
    #[inline(always)]
    pub fn phy_hs_txrequesthsclk(&mut self) -> crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - dsi phy hs_loopback test start check"]
    #[inline(always)]
    pub fn phy_hs_loopback_check(&mut self) -> crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 30 - dsi phy hs_loopback ctrl en"]
    #[inline(always)]
    pub fn phy_hs_loopback_en(&mut self) -> crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC> {
        <crate::BitWriter<'_, PHY_HS_LOOPBACK_CTRL_SPEC>>::new(self, 30)
    }
}
#[doc = "`PHY_HS_LOOPBACK_CTRL` register"]
pub struct PHY_HS_LOOPBACK_CTRL_SPEC;
unsafe impl crate::RegisterSpec for PHY_HS_LOOPBACK_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200;
}
