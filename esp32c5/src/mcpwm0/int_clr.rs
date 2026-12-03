#[doc = "Register `INT_CLR` writer"]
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
    #[doc = "The interrupt clear bit for the timer(0-2) stop event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_STOP` field.</div>"]
    #[inline(always)]
    pub fn timer_stop(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n)
    }
    #[doc = "The interrupt clear bit for the timer(0-2) zero event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_TEZ` field.</div>"]
    #[inline(always)]
    pub fn timer_tez(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 3)
    }
    #[doc = "The interrupt clear bit for the timer(0-2) period event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_TEP` field.</div>"]
    #[inline(always)]
    pub fn timer_tep(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 6)
    }
    #[doc = "The interrupt clear bit for the fault(0-2) event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `FAULT0` field.</div>"]
    #[inline(always)]
    pub fn fault(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 9)
    }
    #[doc = "The interrupt clear bit for the fault(0-2) clear event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `FAULT0_CLR` field.</div>"]
    #[inline(always)]
    pub fn fault_clr(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 12)
    }
    #[doc = "The interrupt clear bit for the operator(PR0,PR1,PR2) compare A event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CMPRPR0_TEA` field.</div>"]
    #[inline(always)]
    pub fn cmpr_tea(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 15)
    }
    #[doc = "The interrupt clear bit for the operator(PR0,PR1,PR2) compare B event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CMPRPR0_TEB` field.</div>"]
    #[inline(always)]
    pub fn cmpr_teb(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 18)
    }
    #[doc = "The interrupt clear bit for the fault handler(0-2) cycle-by-cycle mode action."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_CBC` field.</div>"]
    #[inline(always)]
    pub fn tz_cbc(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 21)
    }
    #[doc = "The interrupt clear bit for the fault handler(0-2) one-shot mode action."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_OST` field.</div>"]
    #[inline(always)]
    pub fn tz_ost(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 24)
    }
    #[doc = "The interrupt clear bit for the capture(0-2) event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CAP0` field.</div>"]
    #[inline(always)]
    pub fn cap(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 27)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x3fff_ffff;
}
