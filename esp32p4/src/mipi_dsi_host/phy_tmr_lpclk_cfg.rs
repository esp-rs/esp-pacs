#[doc = "Register `PHY_TMR_LPCLK_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PHY_TMR_LPCLK_CFG` writer"]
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
    #[doc = "Bits 0:9 - NA"]
    #[inline(always)]
    pub fn phy_clklp2hs_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - NA"]
    #[inline(always)]
    pub fn phy_clkhs2lp_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - NA"]
    #[inline(always)]
    pub fn phy_clklp2hs_time(&mut self) -> crate::FieldWriter<'_, PHY_TMR_LPCLK_CFG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, PHY_TMR_LPCLK_CFG_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:25 - NA"]
    #[inline(always)]
    pub fn phy_clkhs2lp_time(&mut self) -> crate::FieldWriter<'_, PHY_TMR_LPCLK_CFG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, PHY_TMR_LPCLK_CFG_SPEC, 10, u16>>::new(self, 16)
    }
}
#[doc = "`PHY_TMR_LPCLK_CFG` register"]
pub struct PHY_TMR_LPCLK_CFG_SPEC;
unsafe impl crate::RegisterSpec for PHY_TMR_LPCLK_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
