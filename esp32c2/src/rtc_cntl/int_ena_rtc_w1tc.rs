#[doc = "Register `INT_ENA_RTC_W1TC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_ENA_RTC_W1TC` writer"]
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
    #[doc = "Bit 0 - enable sleep wakeup interrupt"]
    #[inline(always)]
    pub fn slp_wakeup(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - enable sleep reject interrupt"]
    #[inline(always)]
    pub fn slp_reject(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - enable RTC WDT interrupt"]
    #[inline(always)]
    pub fn wdt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 9 - enable brown out interrupt"]
    #[inline(always)]
    pub fn brown_out(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - enable RTC main timer interrupt"]
    #[inline(always)]
    pub fn main_timer(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 15 - enable super watch dog interrupt"]
    #[inline(always)]
    pub fn swd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 20 - Need add desc"]
    #[inline(always)]
    pub fn bbpll_cal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - enable sleep wakeup interrupt"]
    #[inline(always)]
    pub fn slp_wakeup(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - enable sleep reject interrupt"]
    #[inline(always)]
    pub fn slp_reject(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - enable RTC WDT interrupt"]
    #[inline(always)]
    pub fn wdt(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 9 - enable brown out interrupt"]
    #[inline(always)]
    pub fn brown_out(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - enable RTC main timer interrupt"]
    #[inline(always)]
    pub fn main_timer(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 15 - enable super watch dog interrupt"]
    #[inline(always)]
    pub fn swd(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 20 - Need add desc"]
    #[inline(always)]
    pub fn bbpll_cal(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 20)
    }
}
#[doc = "`INT_ENA_RTC_W1TC` register"]
pub struct INT_ENA_RTC_W1TC_SPEC;
unsafe impl crate::RegisterSpec for INT_ENA_RTC_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x0010_860b;
}
