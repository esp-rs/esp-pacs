#[doc = "Register `EVT_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EVT_EN` writer"]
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
    #[doc = "Configures whether or not to enable timer(0-2) stop event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_STOP_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_stop_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable timer(0-2) stop event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn timer_stop_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable timer(0-2) equal zero event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_TEZ_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_tez_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 3)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable timer(0-2) equal zero event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn timer_tez_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 3, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable timer(0-2) equal period event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_TEP_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_tep_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 6)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable timer(0-2) equal period event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn timer_tep_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 6, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer equal a event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OP0_TEA_EN` field.</div>"]
    #[inline(always)]
    pub fn op_tea_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 9)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer equal a event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn op_tea_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 9, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer equal b event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OP0_TEB_EN` field.</div>"]
    #[inline(always)]
    pub fn op_teb_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 12)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer equal b event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn op_teb_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 12, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable fault(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_EN` field.</div>"]
    #[inline(always)]
    pub fn f_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 15)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable fault(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn f_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 15, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable fault(0-2) clear event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_CLR_EN` field.</div>"]
    #[inline(always)]
    pub fn f_clr_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 18)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable fault(0-2) clear event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn f_clr_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 18, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable cycle-by-cycle trip(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_CBC_EN` field.</div>"]
    #[inline(always)]
    pub fn tz_cbc_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 21)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable cycle-by-cycle trip(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_cbc_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 21, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable one-shot trip(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_OST_EN` field.</div>"]
    #[inline(always)]
    pub fn tz_ost_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 24)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable one-shot trip(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_ost_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 24, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable capture(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CAP0_EN` field.</div>"]
    #[inline(always)]
    pub fn cap_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 27)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable capture(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn cap_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 27, 1, 1, 3)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Configures whether or not to enable timer(0-2) stop event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_STOP_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_stop_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n)
    }
    #[doc = "Configures whether or not to enable timer(0-2) equal zero event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_TEZ_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_tez_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n + 3)
    }
    #[doc = "Configures whether or not to enable timer(0-2) equal period event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_TEP_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_tep_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n + 6)
    }
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer equal a event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OP0_TEA_EN` field.</div>"]
    #[inline(always)]
    pub fn op_tea_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n + 9)
    }
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer equal b event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OP0_TEB_EN` field.</div>"]
    #[inline(always)]
    pub fn op_teb_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n + 12)
    }
    #[doc = "Configures whether or not to enable fault(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_EN` field.</div>"]
    #[inline(always)]
    pub fn f_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n + 15)
    }
    #[doc = "Configures whether or not to enable fault(0-2) clear event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_CLR_EN` field.</div>"]
    #[inline(always)]
    pub fn f_clr_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n + 18)
    }
    #[doc = "Configures whether or not to enable cycle-by-cycle trip(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_CBC_EN` field.</div>"]
    #[inline(always)]
    pub fn tz_cbc_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n + 21)
    }
    #[doc = "Configures whether or not to enable one-shot trip(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_OST_EN` field.</div>"]
    #[inline(always)]
    pub fn tz_ost_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n + 24)
    }
    #[doc = "Configures whether or not to enable capture(0-2) event generate.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CAP0_EN` field.</div>"]
    #[inline(always)]
    pub fn cap_en(&mut self, n: u8) -> crate::BitWriter<'_, EVT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, EVT_EN_SPEC>>::new(self, n + 27)
    }
}
#[doc = "`EVT_EN` register"]
pub struct EVT_EN_SPEC;
unsafe impl crate::RegisterSpec for EVT_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
