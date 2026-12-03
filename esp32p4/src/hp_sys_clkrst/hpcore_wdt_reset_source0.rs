#[doc = "Register `HPCORE_WDT_RESET_SOURCE0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HPCORE_WDT_RESET_SOURCE0` writer"]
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
    #[doc = "Bit 0 - 1'b0: use wdt0 to reset hpcore0, 1'b1: use wdt1 to reset hpcore0"]
    #[inline(always)]
    pub fn hpcore0_wdt_reset_source_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1'b0: use wdt0 to reset hpcore1, 1'b1: use wdt1 to reset hpcore1"]
    #[inline(always)]
    pub fn hpcore1_wdt_reset_source_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1'b0: use wdt0 to reset hpcore0, 1'b1: use wdt1 to reset hpcore0"]
    #[inline(always)]
    pub fn hpcore0_wdt_reset_source_sel(
        &mut self,
    ) -> crate::BitWriter<'_, HPCORE_WDT_RESET_SOURCE0_SPEC> {
        <crate::BitWriter<'_, HPCORE_WDT_RESET_SOURCE0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1'b0: use wdt0 to reset hpcore1, 1'b1: use wdt1 to reset hpcore1"]
    #[inline(always)]
    pub fn hpcore1_wdt_reset_source_sel(
        &mut self,
    ) -> crate::BitWriter<'_, HPCORE_WDT_RESET_SOURCE0_SPEC> {
        <crate::BitWriter<'_, HPCORE_WDT_RESET_SOURCE0_SPEC>>::new(self, 1)
    }
}
#[doc = "`HPCORE_WDT_RESET_SOURCE0` register"]
pub struct HPCORE_WDT_RESET_SOURCE0_SPEC;
unsafe impl crate::RegisterSpec for HPCORE_WDT_RESET_SOURCE0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
