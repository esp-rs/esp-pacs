#[doc = "Register `HOST_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_CTRL` writer"]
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
    #[doc = "Bit 0 - enable clock lane module of csi phy."]
    #[inline(always)]
    pub fn csi_enableclk(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - enable cfg_clk of csi host module."]
    #[inline(always)]
    pub fn csi_cfg_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - for phy test by loopback dsi phy to csi phy."]
    #[inline(always)]
    pub fn loopbk_test_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - enable clock lane module of csi phy."]
    #[inline(always)]
    pub fn csi_enableclk(&mut self) -> crate::BitWriter<'_, HOST_CTRL_SPEC> {
        <crate::BitWriter<'_, HOST_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - enable cfg_clk of csi host module."]
    #[inline(always)]
    pub fn csi_cfg_clk_en(&mut self) -> crate::BitWriter<'_, HOST_CTRL_SPEC> {
        <crate::BitWriter<'_, HOST_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - for phy test by loopback dsi phy to csi phy."]
    #[inline(always)]
    pub fn loopbk_test_en(&mut self) -> crate::BitWriter<'_, HOST_CTRL_SPEC> {
        <crate::BitWriter<'_, HOST_CTRL_SPEC>>::new(self, 2)
    }
}
#[doc = "`HOST_CTRL` register"]
pub struct HOST_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HOST_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
