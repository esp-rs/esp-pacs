#[doc = "Register `DSI_PHY_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DSI_PHY_CTRL0` writer"]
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
    #[doc = "Bits 0:1 - need_des"]
    #[inline(always)]
    pub fn dphy_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn dphy_cfg_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn dphy_pll_refclk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1 - need_des"]
    #[inline(always)]
    pub fn dphy_clk_src_sel(&mut self) -> crate::FieldWriter<'_, DSI_PHY_CTRL0_SPEC, 2> {
        <crate::FieldWriter<'_, DSI_PHY_CTRL0_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn dphy_cfg_clk_en(&mut self) -> crate::BitWriter<'_, DSI_PHY_CTRL0_SPEC> {
        <crate::BitWriter<'_, DSI_PHY_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn dphy_pll_refclk_en(&mut self) -> crate::BitWriter<'_, DSI_PHY_CTRL0_SPEC> {
        <crate::BitWriter<'_, DSI_PHY_CTRL0_SPEC>>::new(self, 3)
    }
}
#[doc = "`DSI_PHY_CTRL0` register"]
pub struct DSI_PHY_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for DSI_PHY_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
