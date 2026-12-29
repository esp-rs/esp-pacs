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
#[doc = "Configures which PWM timer will be the timing reference for PWM operator0.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OPERATOR_TIMER_SEL {
    #[doc = "0: Select PWM timer 0."]
    Timer0 = 0,
    #[doc = "1: Select PWM timer 1."]
    Timer1 = 1,
    #[doc = "2: Select PWM timer 2."]
    Timer2 = 2,
}
impl From<OPERATOR_TIMER_SEL> for u8 {
    #[inline(always)]
    fn from(variant: OPERATOR_TIMER_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for OPERATOR_TIMER_SEL {
    type Ux = u8;
}
impl crate::IsEnum for OPERATOR_TIMER_SEL {}
impl crate::FieldReader<OPERATOR_TIMER_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<OPERATOR_TIMER_SEL> {
        match self.bits {
            0 => Some(OPERATOR_TIMER_SEL::Timer0),
            1 => Some(OPERATOR_TIMER_SEL::Timer1),
            2 => Some(OPERATOR_TIMER_SEL::Timer2),
            _ => None,
        }
    }
    #[doc = "Select PWM timer 0."]
    #[inline(always)]
    pub fn is_timer0(&self) -> bool {
        *self == OPERATOR_TIMER_SEL::Timer0
    }
    #[doc = "Select PWM timer 1."]
    #[inline(always)]
    pub fn is_timer1(&self) -> bool {
        *self == OPERATOR_TIMER_SEL::Timer1
    }
    #[doc = "Select PWM timer 2."]
    #[inline(always)]
    pub fn is_timer2(&self) -> bool {
        *self == OPERATOR_TIMER_SEL::Timer2
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, OPERATOR_TIMER_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Select PWM timer 0."]
    #[inline(always)]
    pub fn timer0(self) -> &'a mut REG::W {
        self.variant(OPERATOR_TIMER_SEL::Timer0)
    }
    #[doc = "Select PWM timer 1."]
    #[inline(always)]
    pub fn timer1(self) -> &'a mut REG::W {
        self.variant(OPERATOR_TIMER_SEL::Timer1)
    }
    #[doc = "Select PWM timer 2."]
    #[inline(always)]
    pub fn timer2(self) -> &'a mut REG::W {
        self.variant(OPERATOR_TIMER_SEL::Timer2)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures which PWM timer will be the timing reference for PWM operator0.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator0_timersel(&self) -> crate::FieldReader<OPERATOR_TIMER_SEL> {
        <crate::FieldReader<OPERATOR_TIMER_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Configures which PWM timer will be the timing reference for PWM operator1.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator1_timersel(&self) -> crate::FieldReader<OPERATOR_TIMER_SEL> {
        <crate::FieldReader<OPERATOR_TIMER_SEL>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Configures which PWM timer will be the timing reference for PWM operator2.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator2_timersel(&self) -> crate::FieldReader<OPERATOR_TIMER_SEL> {
        <crate::FieldReader<OPERATOR_TIMER_SEL>>::new(((self.bits >> 4) & 3) as u8)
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
    pub fn operator0_timersel(
        &mut self,
    ) -> crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2, OPERATOR_TIMER_SEL> {
        <crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2, OPERATOR_TIMER_SEL>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Configures which PWM timer will be the timing reference for PWM operator1.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator1_timersel(
        &mut self,
    ) -> crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2, OPERATOR_TIMER_SEL> {
        <crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2, OPERATOR_TIMER_SEL>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Configures which PWM timer will be the timing reference for PWM operator2.\\\\0: Timer0\\\\1: Timer1\\\\2: Timer2\\\\3: Invalid, will select timer2"]
    #[inline(always)]
    pub fn operator2_timersel(
        &mut self,
    ) -> crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2, OPERATOR_TIMER_SEL> {
        <crate::FieldWriter<'_, OPERATOR_TIMERSEL_SPEC, 2, OPERATOR_TIMER_SEL>>::new(self, 4)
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
