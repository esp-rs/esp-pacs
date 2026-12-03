#[doc = "Register `INT_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "The interrupt status bit for the timer(0-2) stop event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_STOP` field.</div>"]
    #[inline(always)]
    pub fn timer_stop(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the timer(0-2) stop event."]
    #[inline(always)]
    pub fn timer_stop_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 3)
    }
    #[doc = "The interrupt status bit for the timer(0-2) zero event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_TEZ` field.</div>"]
    #[inline(always)]
    pub fn timer_tez(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 3)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the timer(0-2) zero event."]
    #[inline(always)]
    pub fn timer_tez_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 3, 1, 1, 3)
    }
    #[doc = "The interrupt status bit for the timer(0-2) period event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_TEP` field.</div>"]
    #[inline(always)]
    pub fn timer_tep(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 6)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the timer(0-2) period event."]
    #[inline(always)]
    pub fn timer_tep_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 6, 1, 1, 3)
    }
    #[doc = "The interrupt status bit for the fault(0-2) event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `FAULT0` field.</div>"]
    #[inline(always)]
    pub fn fault(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 9)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the fault(0-2) event."]
    #[inline(always)]
    pub fn fault_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 9, 1, 1, 3)
    }
    #[doc = "The interrupt status bit for the fault(0-2) clear event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `FAULT0_CLR` field.</div>"]
    #[inline(always)]
    pub fn fault_clr(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 12)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the fault(0-2) clear event."]
    #[inline(always)]
    pub fn fault_clr_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 12, 1, 1, 3)
    }
    #[doc = "The interrupt status bit for the operator(PR0,PR1,PR2) compare A event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CMPRPR0_TEA` field.</div>"]
    #[inline(always)]
    pub fn cmpr_tea(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 15)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the operator(PR0,PR1,PR2) compare A event."]
    #[inline(always)]
    pub fn cmpr_tea_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 15, 1, 1, 3)
    }
    #[doc = "The interrupt status bit for the operator(PR0,PR1,PR2) compare B event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CMPRPR0_TEB` field.</div>"]
    #[inline(always)]
    pub fn cmpr_teb(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 18)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the operator(PR0,PR1,PR2) compare B event."]
    #[inline(always)]
    pub fn cmpr_teb_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 18, 1, 1, 3)
    }
    #[doc = "The interrupt status bit for the fault handler(0-2) cycle-by-cycle mode action."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_CBC` field.</div>"]
    #[inline(always)]
    pub fn tz_cbc(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 21)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the fault handler(0-2) cycle-by-cycle mode action."]
    #[inline(always)]
    pub fn tz_cbc_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 21, 1, 1, 3)
    }
    #[doc = "The interrupt status bit for the fault handler(0-2) one-shot mode action."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_OST` field.</div>"]
    #[inline(always)]
    pub fn tz_ost(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 24)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the fault handler(0-2) one-shot mode action."]
    #[inline(always)]
    pub fn tz_ost_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 24, 1, 1, 3)
    }
    #[doc = "The interrupt status bit for the capture(0-2) event."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CAP0` field.</div>"]
    #[inline(always)]
    pub fn cap(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 27)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The interrupt status bit for the capture(0-2) event."]
    #[inline(always)]
    pub fn cap_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 27, 1, 1, 3)
    }
}
#[doc = "`INT_ST` register"]
pub struct INT_ST_SPEC;
unsafe impl crate::RegisterSpec for INT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
