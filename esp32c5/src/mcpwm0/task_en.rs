#[doc = "Register `TASK_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TASK_EN` writer"]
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
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer stamp A's shadow register update task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CMPR0_A_UP_EN` field.</div>"]
    #[inline(always)]
    pub fn cmpr_a_up_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer stamp A's shadow register update task receive.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn cmpr_a_up_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer stamp B's shadow register update task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CMPR0_B_UP_EN` field.</div>"]
    #[inline(always)]
    pub fn cmpr_b_up_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 3)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer stamp B's shadow register update task receive.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn cmpr_b_up_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 3, 1, 1, 3)
    }
    #[doc = "Bit 6 - Configures whether or not to enable all PWM generate stop task receive.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn gen_stop_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Configures whether or not to enable timer(0-2) sync task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_SYNC_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_sync_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 7)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable timer(0-2) sync task receive.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn timer_sync_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 7, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable timer(0-2) period update task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_PERIOD_UP_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_period_up_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 10)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable timer(0-2) period update task receive.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn timer_period_up_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 10, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable one shot trip(0-2) task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_OST_EN` field.</div>"]
    #[inline(always)]
    pub fn tz_ost_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 13)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable one shot trip(0-2) task receive.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn tz_ost_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 13, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable one shot trip(0-2) clear task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CLR0_OST_EN` field.</div>"]
    #[inline(always)]
    pub fn clr_ost_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 16)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable one shot trip(0-2) clear task receive.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn clr_ost_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 16, 1, 1, 3)
    }
    #[doc = "Configures whether or not to enable capture(0-2) task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CAP0_EN` field.</div>"]
    #[inline(always)]
    pub fn cap_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 19)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable capture(0-2) task receive.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn cap_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 19, 1, 1, 3)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer stamp A's shadow register update task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CMPR0_A_UP_EN` field.</div>"]
    #[inline(always)]
    pub fn cmpr_a_up_en(&mut self, n: u8) -> crate::BitWriter<'_, TASK_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, TASK_EN_SPEC>>::new(self, n)
    }
    #[doc = "Configures whether or not to enable PWM generator(0-2) timer stamp B's shadow register update task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CMPR0_B_UP_EN` field.</div>"]
    #[inline(always)]
    pub fn cmpr_b_up_en(&mut self, n: u8) -> crate::BitWriter<'_, TASK_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, TASK_EN_SPEC>>::new(self, n + 3)
    }
    #[doc = "Bit 6 - Configures whether or not to enable all PWM generate stop task receive.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn gen_stop_en(&mut self) -> crate::BitWriter<'_, TASK_EN_SPEC> {
        <crate::BitWriter<'_, TASK_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Configures whether or not to enable timer(0-2) sync task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_SYNC_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_sync_en(&mut self, n: u8) -> crate::BitWriter<'_, TASK_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, TASK_EN_SPEC>>::new(self, n + 7)
    }
    #[doc = "Configures whether or not to enable timer(0-2) period update task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_PERIOD_UP_EN` field.</div>"]
    #[inline(always)]
    pub fn timer_period_up_en(&mut self, n: u8) -> crate::BitWriter<'_, TASK_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, TASK_EN_SPEC>>::new(self, n + 10)
    }
    #[doc = "Configures whether or not to enable one shot trip(0-2) task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TZ0_OST_EN` field.</div>"]
    #[inline(always)]
    pub fn tz_ost_en(&mut self, n: u8) -> crate::BitWriter<'_, TASK_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, TASK_EN_SPEC>>::new(self, n + 13)
    }
    #[doc = "Configures whether or not to enable one shot trip(0-2) clear task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CLR0_OST_EN` field.</div>"]
    #[inline(always)]
    pub fn clr_ost_en(&mut self, n: u8) -> crate::BitWriter<'_, TASK_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, TASK_EN_SPEC>>::new(self, n + 16)
    }
    #[doc = "Configures whether or not to enable capture(0-2) task receive.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CAP0_EN` field.</div>"]
    #[inline(always)]
    pub fn cap_en(&mut self, n: u8) -> crate::BitWriter<'_, TASK_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, TASK_EN_SPEC>>::new(self, n + 19)
    }
}
#[doc = "`TASK_EN` register"]
pub struct TASK_EN_SPEC;
unsafe impl crate::RegisterSpec for TASK_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
