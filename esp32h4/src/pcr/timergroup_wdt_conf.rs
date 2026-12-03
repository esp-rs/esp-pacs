#[doc = "Register `TIMERGROUP_WDT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMERGROUP_WDT_CONF` writer"]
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
    #[doc = "Bit 0 - Set 1 to reset timer_group0 wdt module"]
    #[inline(always)]
    pub fn tg0_wdt_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to reset timer_group1 wdt module"]
    #[inline(always)]
    pub fn tg1_wdt_rst_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set 1 to reset timer_group0 wdt module"]
    #[inline(always)]
    pub fn tg0_wdt_rst_en(&mut self) -> crate::BitWriter<'_, TIMERGROUP_WDT_CONF_SPEC> {
        <crate::BitWriter<'_, TIMERGROUP_WDT_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to reset timer_group1 wdt module"]
    #[inline(always)]
    pub fn tg1_wdt_rst_en(&mut self) -> crate::BitWriter<'_, TIMERGROUP_WDT_CONF_SPEC> {
        <crate::BitWriter<'_, TIMERGROUP_WDT_CONF_SPEC>>::new(self, 1)
    }
}
#[doc = "`TIMERGROUP_WDT_CONF` register"]
pub struct TIMERGROUP_WDT_CONF_SPEC;
unsafe impl crate::RegisterSpec for TIMERGROUP_WDT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
