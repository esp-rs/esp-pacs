#[doc = "Register `PHY_IF_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PHY_IF_CFG` writer"]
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
    #[doc = "Bits 0:1 - NA"]
    #[inline(always)]
    pub fn n_lanes(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 8:15 - NA"]
    #[inline(always)]
    pub fn phy_stop_wait_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - NA"]
    #[inline(always)]
    pub fn n_lanes(&mut self) -> crate::FieldWriter<'_, PHY_IF_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, PHY_IF_CFG_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - NA"]
    #[inline(always)]
    pub fn phy_stop_wait_time(&mut self) -> crate::FieldWriter<'_, PHY_IF_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, PHY_IF_CFG_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`PHY_IF_CFG` register"]
pub struct PHY_IF_CFG_SPEC;
unsafe impl crate::RegisterSpec for PHY_IF_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
