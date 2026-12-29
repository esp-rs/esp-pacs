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
#[doc = "1'b0: use wdt0 to reset hpcore0, 1'b1: use wdt1 to reset hpcore0\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WDT_RESET_SOURCE {
    #[doc = "0: Use WDT0 to reset the HP core."]
    Wdt0 = 0,
    #[doc = "1: Use WDT1 to reset the HP core."]
    Wdt1 = 1,
}
impl From<WDT_RESET_SOURCE> for bool {
    #[inline(always)]
    fn from(variant: WDT_RESET_SOURCE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<WDT_RESET_SOURCE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WDT_RESET_SOURCE {
        match self.bits {
            false => WDT_RESET_SOURCE::Wdt0,
            true => WDT_RESET_SOURCE::Wdt1,
        }
    }
    #[doc = "Use WDT0 to reset the HP core."]
    #[inline(always)]
    pub fn is_wdt0(&self) -> bool {
        *self == WDT_RESET_SOURCE::Wdt0
    }
    #[doc = "Use WDT1 to reset the HP core."]
    #[inline(always)]
    pub fn is_wdt1(&self) -> bool {
        *self == WDT_RESET_SOURCE::Wdt1
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, WDT_RESET_SOURCE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Use WDT0 to reset the HP core."]
    #[inline(always)]
    pub fn wdt0(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_SOURCE::Wdt0)
    }
    #[doc = "Use WDT1 to reset the HP core."]
    #[inline(always)]
    pub fn wdt1(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_SOURCE::Wdt1)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - 1'b0: use wdt0 to reset hpcore0, 1'b1: use wdt1 to reset hpcore0"]
    #[inline(always)]
    pub fn hpcore0_wdt_reset_source_sel(&self) -> crate::BitReader<WDT_RESET_SOURCE> {
        <crate::BitReader<WDT_RESET_SOURCE>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1'b0: use wdt0 to reset hpcore1, 1'b1: use wdt1 to reset hpcore1"]
    #[inline(always)]
    pub fn hpcore1_wdt_reset_source_sel(&self) -> crate::BitReader<WDT_RESET_SOURCE> {
        <crate::BitReader<WDT_RESET_SOURCE>>::new(((self.bits >> 1) & 1) != 0)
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
    ) -> crate::BitWriter<'_, HPCORE_WDT_RESET_SOURCE0_SPEC, WDT_RESET_SOURCE> {
        <crate::BitWriter<'_, HPCORE_WDT_RESET_SOURCE0_SPEC, WDT_RESET_SOURCE>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1'b0: use wdt0 to reset hpcore1, 1'b1: use wdt1 to reset hpcore1"]
    #[inline(always)]
    pub fn hpcore1_wdt_reset_source_sel(
        &mut self,
    ) -> crate::BitWriter<'_, HPCORE_WDT_RESET_SOURCE0_SPEC, WDT_RESET_SOURCE> {
        <crate::BitWriter<'_, HPCORE_WDT_RESET_SOURCE0_SPEC, WDT_RESET_SOURCE>>::new(self, 1)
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
