#[doc = "Register `PHY_SHUTDOWNZ` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PHY_SHUTDOWNZ` writer"]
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
    pub fn phy_shutdownz(&mut self) -> crate::BitWriter<'_, PHY_SHUTDOWNZ_SPEC> {
        <crate::BitWriter<'_, PHY_SHUTDOWNZ_SPEC>>::new(self, 0)
    }
}
#[doc = "`PHY_SHUTDOWNZ` register"]
pub struct PHY_SHUTDOWNZ_SPEC;
unsafe impl crate::RegisterSpec for PHY_SHUTDOWNZ_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
