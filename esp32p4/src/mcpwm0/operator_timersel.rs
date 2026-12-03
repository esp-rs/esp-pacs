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
    #[doc = "Bits 0:1 - Configures which PWM timer will be the timing reference for PWM operator0.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator0_timersel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Configures which PWM timer will be the timing reference for PWM operator1.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator1_timersel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Configures which PWM timer will be the timing reference for PWM operator2.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator2_timersel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures which PWM timer will be the timing reference for PWM operator0.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator0_timersel(&mut self) -> crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2> {
        <crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Configures which PWM timer will be the timing reference for PWM operator1.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator1_timersel(&mut self) -> crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2> {
        <crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Configures which PWM timer will be the timing reference for PWM operator2.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator2_timersel(&mut self) -> crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2> {
        <crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2>>::new(self, 4)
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
