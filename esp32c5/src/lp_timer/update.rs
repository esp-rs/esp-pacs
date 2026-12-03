#[doc = "Register `UPDATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `UPDATE` writer"]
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
    #[doc = "Bit 28 - Selects the triggering condition for the RTC timer,triggered when regdma working"]
    #[inline(always)]
    pub fn main_timer_regdma_work(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Selects the triggering condition for the RTC timer,triggered when XTAL\\_CLK powers up"]
    #[inline(always)]
    pub fn main_timer_xtal_off(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Selects the triggering condition for the RTC timer,triggered when CPU enters or exits the stall state."]
    #[inline(always)]
    pub fn main_timer_sys_stall(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Selects the triggering condition for the RTC timer,triggered when resetting digital core completes"]
    #[inline(always)]
    pub fn main_timer_sys_rst(&self) -> crate::BitReader {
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
    #[doc = "Bit 27 - Triggers timer by software"]
    #[inline(always)]
    pub fn main_timer_update(&mut self) -> crate::BitWriter<'_, UPDATE_SPEC> {
        <crate::BitWriter<'_, UPDATE_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Selects the triggering condition for the RTC timer,triggered when regdma working"]
    #[inline(always)]
    pub fn main_timer_regdma_work(&mut self) -> crate::BitWriter<'_, UPDATE_SPEC> {
        <crate::BitWriter<'_, UPDATE_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Selects the triggering condition for the RTC timer,triggered when XTAL\\_CLK powers up"]
    #[inline(always)]
    pub fn main_timer_xtal_off(&mut self) -> crate::BitWriter<'_, UPDATE_SPEC> {
        <crate::BitWriter<'_, UPDATE_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Selects the triggering condition for the RTC timer,triggered when CPU enters or exits the stall state."]
    #[inline(always)]
    pub fn main_timer_sys_stall(&mut self) -> crate::BitWriter<'_, UPDATE_SPEC> {
        <crate::BitWriter<'_, UPDATE_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Selects the triggering condition for the RTC timer,triggered when resetting digital core completes"]
    #[inline(always)]
    pub fn main_timer_sys_rst(&mut self) -> crate::BitWriter<'_, UPDATE_SPEC> {
        <crate::BitWriter<'_, UPDATE_SPEC>>::new(self, 31)
    }
}
#[doc = "`UPDATE` register"]
pub struct UPDATE_SPEC;
unsafe impl crate::RegisterSpec for UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
