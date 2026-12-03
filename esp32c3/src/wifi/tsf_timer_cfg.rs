#[doc = "Register `TSF_TIMER_CFG%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TSF_TIMER_CFG%s` writer"]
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
    #[doc = "Bit 30 - Wake the SoC when the timer fires, set by tsf_hal_set_timer_soc_wakeup_enable"]
    #[inline(always)]
    pub fn soc_wakeup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set by tsf_hal_set_timer_enable"]
    #[inline(always)]
    pub fn enable(&self) -> crate::BitReader {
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
    #[doc = "Bit 30 - Wake the SoC when the timer fires, set by tsf_hal_set_timer_soc_wakeup_enable"]
    #[inline(always)]
    pub fn soc_wakeup(&mut self) -> crate::BitWriter<'_, TSF_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, TSF_TIMER_CFG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set by tsf_hal_set_timer_enable"]
    #[inline(always)]
    pub fn enable(&mut self) -> crate::BitWriter<'_, TSF_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, TSF_TIMER_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`TSF_TIMER_CFG%s` register"]
pub struct TSF_TIMER_CFG_SPEC;
unsafe impl crate::RegisterSpec for TSF_TIMER_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
