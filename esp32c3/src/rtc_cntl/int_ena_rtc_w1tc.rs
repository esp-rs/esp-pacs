#[doc = "Register `INT_ENA_RTC_W1TC` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - clear sleep wakeup interrupt enable"]
    #[inline(always)]
    pub fn slp_wakeup(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - clear sleep reject interrupt enable"]
    #[inline(always)]
    pub fn slp_reject(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - clear RTC WDT interrupt enable"]
    #[inline(always)]
    pub fn wdt(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 9 - clear brown out interrupt enable"]
    #[inline(always)]
    pub fn brown_out(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Clear RTC main timer interrupt enable"]
    #[inline(always)]
    pub fn main_timer(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 15 - clear super watch dog interrupt enable"]
    #[inline(always)]
    pub fn swd(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - clear xtal32k_dead interrupt enable"]
    #[inline(always)]
    pub fn xtal32k_dead(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 19 - clear gitch det interrupt enable"]
    #[inline(always)]
    pub fn glitch_det(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - clear bbpll cal interrupt enable"]
    #[inline(always)]
    pub fn bbpll_cal(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 20)
    }
}
#[doc = "`INT_ENA_RTC_W1TC` register"]
pub struct INT_ENA_RTC_W1TC_SPEC;
unsafe impl crate::RegisterSpec for INT_ENA_RTC_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x0019_860b;
}
