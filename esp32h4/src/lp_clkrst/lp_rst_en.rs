#[doc = "Register `LP_RST_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_RST_EN` writer"]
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
    #[doc = "Bit 25 - Configures whether or not to reset HUK 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn huk_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Configures whether or not to reset bletimer part 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn aon_bletimer_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Configures whether or not to reset TOUCH part 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn aon_touch_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Configures whether or not to reset EFUSE_CTRL always-on part 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn aon_efuse_core_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures whether or not to reset LP_TIMER 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn lp_timer_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Configures whether or not to reset LP_WDT and super watch dog 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn wdt_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Configures whether or not to reset analog peri, include brownout controller 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn ana_peri_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 25 - Configures whether or not to reset HUK 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn huk_reset_en(&mut self) -> crate::BitWriter<'_, LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_RST_EN_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Configures whether or not to reset bletimer part 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn aon_bletimer_reset_en(&mut self) -> crate::BitWriter<'_, LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_RST_EN_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configures whether or not to reset TOUCH part 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn aon_touch_reset_en(&mut self) -> crate::BitWriter<'_, LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_RST_EN_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether or not to reset EFUSE_CTRL always-on part 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn aon_efuse_core_reset_en(&mut self) -> crate::BitWriter<'_, LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_RST_EN_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether or not to reset LP_TIMER 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn lp_timer_reset_en(&mut self) -> crate::BitWriter<'_, LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_RST_EN_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures whether or not to reset LP_WDT and super watch dog 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn wdt_reset_en(&mut self) -> crate::BitWriter<'_, LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_RST_EN_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether or not to reset analog peri, include brownout controller 0: Invalid.No effect 1: Reset"]
    #[inline(always)]
    pub fn ana_peri_reset_en(&mut self) -> crate::BitWriter<'_, LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_RST_EN_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_RST_EN` register"]
pub struct LP_RST_EN_SPEC;
unsafe impl crate::RegisterSpec for LP_RST_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
