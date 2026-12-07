#[doc = "Register `OPERATOR_TIMERSEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OPERATOR_TIMERSEL` writer"]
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
    #[doc = "Configures which PWM timer will be the timing reference for PWM operator(0-2).\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OPERATOR0_TIMERSEL` field.</div>"]
    #[inline(always)]
    pub fn operator_timersel(&self, n: u8) -> crate::FieldReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::FieldReader>::new(((self.bits >> (n * 2)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures which PWM timer will be the timing reference for PWM operator(0-2).\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator_timersel_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader> {
        crate::FieldArrayIter::new(self.bits, 0, 2, 3, 3)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Configures which PWM timer will be the timing reference for PWM operator(0-2).\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OPERATOR0_TIMERSEL` field.</div>"]
    #[inline(always)]
    pub fn operator_timersel(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2>>::new(self, n * 2)
    }
}
#[doc = "`OPERATOR_TIMERSEL` register"]
pub struct OPERATOR_TIMERSEL_SPEC;
unsafe impl crate::RegisterSpec for OPERATOR_TIMERSEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
