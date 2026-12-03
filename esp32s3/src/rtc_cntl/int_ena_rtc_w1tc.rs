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
    #[doc = "Bit 2 - enable SDIO idle interrupt"]
    #[inline(always)]
    pub fn sdio_idle(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - enable RTC WDT interrupt"]
    #[inline(always)]
    pub fn wdt(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - enable touch scan done interrupt"]
    #[inline(always)]
    pub fn touch_scan_done(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - enable ULP-coprocessor interrupt"]
    #[inline(always)]
    pub fn ulp_cp(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - enable touch done interrupt"]
    #[inline(always)]
    pub fn touch_done(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - enable touch active interrupt"]
    #[inline(always)]
    pub fn touch_active(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - enable touch inactive interrupt"]
    #[inline(always)]
    pub fn touch_inactive(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 8)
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
    #[doc = "Bit 11 - enable saradc1 interrupt"]
    #[inline(always)]
    pub fn saradc1(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - enable tsens interrupt"]
    #[inline(always)]
    pub fn tsens(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - enable riscV cocpu interrupt"]
    #[inline(always)]
    pub fn cocpu(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - enable saradc2 interrupt"]
    #[inline(always)]
    pub fn saradc2(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - enable super watch dog interrupt"]
    #[inline(always)]
    pub fn swd(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - enable xtal32k_dead interrupt"]
    #[inline(always)]
    pub fn xtal32k_dead(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - enable cocpu trap interrupt"]
    #[inline(always)]
    pub fn cocpu_trap(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - enable touch timeout interrupt"]
    #[inline(always)]
    pub fn touch_timeout(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - enbale gitch det interrupt"]
    #[inline(always)]
    pub fn glitch_det(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
        <crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - enbale touch approach_loop done interrupt"]
    #[inline(always)]
    pub fn touch_approach_loop_done(&mut self) -> crate::BitWriter1C<'_, INT_ENA_RTC_W1TC_SPEC> {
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
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x001f_ffff;
}
