#[doc = "Register `TIMER%s_CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER%s_CFG1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures whether or not to start/stop PWM timer%s.\\\\0: If PWM timer%s starts, then stops at TEZ\\\\1: If timer%s starts, then stops at TEP\\\\2: PWM timer%s starts and runs on\\\\3: Timer%s starts and stops at the next TEZ\\\\4: Timer0 starts and stops at the next TEP.\\\\TEP here and below means the event that happens when the timer equals to period\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum START {
    #[doc = "0: Stop at TEZ."]
    StopAtTez      = 0,
    #[doc = "1: Stop at TEP."]
    StopAtTep      = 1,
    #[doc = "2: Start and run continuously."]
    StartFreeRun   = 2,
    #[doc = "3: Start and stop at next TEZ."]
    StartStopAtTez = 3,
    #[doc = "4: Start and stop at next TEP."]
    StartStopAtTep = 4,
}
impl From<START> for u8 {
    #[inline(always)]
    fn from(variant: START) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for START {
    type Ux = u8;
}
impl crate::IsEnum for START {}
impl crate::FieldReader<START> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<START> {
        match self.bits {
            0 => Some(START::StopAtTez),
            1 => Some(START::StopAtTep),
            2 => Some(START::StartFreeRun),
            3 => Some(START::StartStopAtTez),
            4 => Some(START::StartStopAtTep),
            _ => None,
        }
    }
    #[doc = "Stop at TEZ."]
    #[inline(always)]
    pub fn is_stop_at_tez(&self) -> bool {
        *self == START::StopAtTez
    }
    #[doc = "Stop at TEP."]
    #[inline(always)]
    pub fn is_stop_at_tep(&self) -> bool {
        *self == START::StopAtTep
    }
    #[doc = "Start and run continuously."]
    #[inline(always)]
    pub fn is_start_free_run(&self) -> bool {
        *self == START::StartFreeRun
    }
    #[doc = "Start and stop at next TEZ."]
    #[inline(always)]
    pub fn is_start_stop_at_tez(&self) -> bool {
        *self == START::StartStopAtTez
    }
    #[doc = "Start and stop at next TEP."]
    #[inline(always)]
    pub fn is_start_stop_at_tep(&self) -> bool {
        *self == START::StartStopAtTep
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, START>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Stop at TEZ."]
    #[inline(always)]
    pub fn stop_at_tez(self) -> &'a mut REG::W {
        self.variant(START::StopAtTez)
    }
    #[doc = "Stop at TEP."]
    #[inline(always)]
    pub fn stop_at_tep(self) -> &'a mut REG::W {
        self.variant(START::StopAtTep)
    }
    #[doc = "Start and run continuously."]
    #[inline(always)]
    pub fn start_free_run(self) -> &'a mut REG::W {
        self.variant(START::StartFreeRun)
    }
    #[doc = "Start and stop at next TEZ."]
    #[inline(always)]
    pub fn start_stop_at_tez(self) -> &'a mut REG::W {
        self.variant(START::StartStopAtTez)
    }
    #[doc = "Start and stop at next TEP."]
    #[inline(always)]
    pub fn start_stop_at_tep(self) -> &'a mut REG::W {
        self.variant(START::StartStopAtTep)
    }
}
#[doc = "Configures the working mode of PWM timer%s.\\\\0: Freeze\\\\1: Increase mode\\\\2: Decrease mode\\\\3: Up-down mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MOD {
    #[doc = "0: Timer frozen."]
    Freeze   = 0,
    #[doc = "1: Increase mode."]
    Increase = 1,
    #[doc = "2: Decrease mode."]
    Decrease = 2,
    #[doc = "3: Up-down mode."]
    UpDown   = 3,
}
impl From<MOD> for u8 {
    #[inline(always)]
    fn from(variant: MOD) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MOD {
    type Ux = u8;
}
impl crate::IsEnum for MOD {}
impl crate::FieldReader<MOD> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MOD {
        match self.bits {
            0 => MOD::Freeze,
            1 => MOD::Increase,
            2 => MOD::Decrease,
            3 => MOD::UpDown,
            _ => unreachable!(),
        }
    }
    #[doc = "Timer frozen."]
    #[inline(always)]
    pub fn is_freeze(&self) -> bool {
        *self == MOD::Freeze
    }
    #[doc = "Increase mode."]
    #[inline(always)]
    pub fn is_increase(&self) -> bool {
        *self == MOD::Increase
    }
    #[doc = "Decrease mode."]
    #[inline(always)]
    pub fn is_decrease(&self) -> bool {
        *self == MOD::Decrease
    }
    #[doc = "Up-down mode."]
    #[inline(always)]
    pub fn is_up_down(&self) -> bool {
        *self == MOD::UpDown
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, MOD, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Timer frozen."]
    #[inline(always)]
    pub fn freeze(self) -> &'a mut REG::W {
        self.variant(MOD::Freeze)
    }
    #[doc = "Increase mode."]
    #[inline(always)]
    pub fn increase(self) -> &'a mut REG::W {
        self.variant(MOD::Increase)
    }
    #[doc = "Decrease mode."]
    #[inline(always)]
    pub fn decrease(self) -> &'a mut REG::W {
        self.variant(MOD::Decrease)
    }
    #[doc = "Up-down mode."]
    #[inline(always)]
    pub fn up_down(self) -> &'a mut REG::W {
        self.variant(MOD::UpDown)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Configures whether or not to start/stop PWM timer%s.\\\\0: If PWM timer%s starts, then stops at TEZ\\\\1: If timer%s starts, then stops at TEP\\\\2: PWM timer%s starts and runs on\\\\3: Timer%s starts and stops at the next TEZ\\\\4: Timer0 starts and stops at the next TEP.\\\\TEP here and below means the event that happens when the timer equals to period"]
    #[inline(always)]
    pub fn timer_start(&self) -> crate::FieldReader<START> {
        <crate::FieldReader<START>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:4 - Configures the working mode of PWM timer%s.\\\\0: Freeze\\\\1: Increase mode\\\\2: Decrease mode\\\\3: Up-down mode"]
    #[inline(always)]
    pub fn timer_mod(&self) -> crate::FieldReader<MOD> {
        <crate::FieldReader<MOD>>::new(((self.bits >> 3) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures whether or not to start/stop PWM timer%s.\\\\0: If PWM timer%s starts, then stops at TEZ\\\\1: If timer%s starts, then stops at TEP\\\\2: PWM timer%s starts and runs on\\\\3: Timer%s starts and stops at the next TEZ\\\\4: Timer0 starts and stops at the next TEP.\\\\TEP here and below means the event that happens when the timer equals to period"]
    #[inline(always)]
    pub fn timer_start(&mut self) -> crate::FieldWriter<'_, TIMER_CFG1_SPEC, 3, START> {
        <crate::FieldWriter<'_, TIMER_CFG1_SPEC, 3, START>>::new(self, 0)
    }
    #[doc = "Bits 3:4 - Configures the working mode of PWM timer%s.\\\\0: Freeze\\\\1: Increase mode\\\\2: Decrease mode\\\\3: Up-down mode"]
    #[inline(always)]
    pub fn timer_mod(&mut self) -> crate::FieldWriter<'_, TIMER_CFG1_SPEC, 2, MOD, crate::Safe> {
        <crate::FieldWriter<'_, TIMER_CFG1_SPEC, 2, MOD, crate::Safe>>::new(self, 3)
    }
}
#[doc = "`TIMER%s_CFG1` register"]
pub struct TIMER_CFG1_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
