#[doc = "Register `INT_FORCE_PHY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_FORCE_PHY` writer"]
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
    pub fn force_phy_errsoths_0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn force_phy_errsoths_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn force_phy_erresc_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn force_phy_erresc_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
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
    pub fn force_phy_errsoths_0(&mut self) -> crate::BitWriter<'_, INT_FORCE_PHY_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_PHY_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn force_phy_errsoths_1(&mut self) -> crate::BitWriter<'_, INT_FORCE_PHY_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_PHY_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn force_phy_erresc_0(&mut self) -> crate::BitWriter<'_, INT_FORCE_PHY_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_PHY_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn force_phy_erresc_1(&mut self) -> crate::BitWriter<'_, INT_FORCE_PHY_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_PHY_SPEC>>::new(self, 17)
    }
}
#[doc = "`INT_FORCE_PHY` register"]
pub struct INT_FORCE_PHY_SPEC;
unsafe impl crate::RegisterSpec for INT_FORCE_PHY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
