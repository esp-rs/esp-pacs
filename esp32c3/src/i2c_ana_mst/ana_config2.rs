#[doc = "Register `ANA_CONFIG2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ANA_CONFIG2` writer"]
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
    #[doc = "Bit 14 - Route the baseband PLL to analog I2C master 0"]
    #[inline(always)]
    pub fn bbpll_mst0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 14 - Route the baseband PLL to analog I2C master 0"]
    #[inline(always)]
    pub fn bbpll_mst0(&mut self) -> crate::BitWriter<'_, ANA_CONFIG2_SPEC> {
        <crate::BitWriter<'_, ANA_CONFIG2_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&mut self) -> crate::BitWriter<'_, ANA_CONFIG2_SPEC> {
        <crate::BitWriter<'_, ANA_CONFIG2_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&mut self) -> crate::BitWriter<'_, ANA_CONFIG2_SPEC> {
        <crate::BitWriter<'_, ANA_CONFIG2_SPEC>>::new(self, 18)
    }
}
#[doc = "`ANA_CONFIG2` register"]
pub struct ANA_CONFIG2_SPEC;
unsafe impl crate::RegisterSpec for ANA_CONFIG2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
