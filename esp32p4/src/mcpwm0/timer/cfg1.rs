#[doc = "Register `CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CFG1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures whether or not to start/stop PWM timer%s.\\\\0: If PWM timer%s starts, then stops at TEZ\\\\1: If timer%s starts, then stops at TEP\\\\2: PWM timer%s starts and runs on\\\\3: Timer%s starts and stops at the next TEZ\\\\4: Timer0 starts and stops at the next TEP.\\\\TEP here and below means the event that happens when the timer equals to period\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TIMER_START {
    #[doc = "0: Stop timer at TEZ."]
    StopAtTez      = 0,
    #[doc = "1: Stop timer at TEP."]
    StopAtTep      = 1,
    #[doc = "2: Run timer continuously."]
    StartFreeRun   = 2,
    #[doc = "3: Start and stop at next TEZ."]
    StartStopAtTez = 3,
    #[doc = "4: Start and stop at next TEP."]
    StartStopAtTep = 4,
}
impl From<TIMER_START> for u8 {
    #[inline(always)]
    fn from(variant: TIMER_START) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TIMER_START {
    type Ux = u8;
}
impl crate::IsEnum for TIMER_START {}
impl crate::FieldReader<TIMER_START> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TIMER_START> {
        match self.bits {
            0 => Some(TIMER_START::StopAtTez),
            1 => Some(TIMER_START::StopAtTep),
            2 => Some(TIMER_START::StartFreeRun),
            3 => Some(TIMER_START::StartStopAtTez),
            4 => Some(TIMER_START::StartStopAtTep),
            _ => None,
        }
    }
    #[doc = "Stop timer at TEZ."]
    #[inline(always)]
    pub fn is_stop_at_tez(&self) -> bool {
        *self == TIMER_START::StopAtTez
    }
    #[doc = "Stop timer at TEP."]
    #[inline(always)]
    pub fn is_stop_at_tep(&self) -> bool {
        *self == TIMER_START::StopAtTep
    }
    #[doc = "Run timer continuously."]
    #[inline(always)]
    pub fn is_start_free_run(&self) -> bool {
        *self == TIMER_START::StartFreeRun
    }
    #[doc = "Start and stop at next TEZ."]
    #[inline(always)]
    pub fn is_start_stop_at_tez(&self) -> bool {
        *self == TIMER_START::StartStopAtTez
    }
    #[doc = "Start and stop at next TEP."]
    #[inline(always)]
    pub fn is_start_stop_at_tep(&self) -> bool {
        *self == TIMER_START::StartStopAtTep
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, TIMER_START>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Stop timer at TEZ."]
    #[inline(always)]
    pub fn stop_at_tez(self) -> &'a mut REG::W {
        self.variant(TIMER_START::StopAtTez)
    }
    #[doc = "Stop timer at TEP."]
    #[inline(always)]
    pub fn stop_at_tep(self) -> &'a mut REG::W {
        self.variant(TIMER_START::StopAtTep)
    }
    #[doc = "Run timer continuously."]
    #[inline(always)]
    pub fn start_free_run(self) -> &'a mut REG::W {
        self.variant(TIMER_START::StartFreeRun)
    }
    #[doc = "Start and stop at next TEZ."]
    #[inline(always)]
    pub fn start_stop_at_tez(self) -> &'a mut REG::W {
        self.variant(TIMER_START::StartStopAtTez)
    }
    #[doc = "Start and stop at next TEP."]
    #[inline(always)]
    pub fn start_stop_at_tep(self) -> &'a mut REG::W {
        self.variant(TIMER_START::StartStopAtTep)
    }
}
#[doc = "Configures the working mode of PWM timer%s.\\\\0: Freeze\\\\1: Increase mode\\\\2: Decrease mode\\\\3: Up-down mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TIMER_MOD {
    #[doc = "0: Freeze timer."]
    Freeze   = 0,
    #[doc = "1: Increasing mode."]
    Increase = 1,
    #[doc = "2: Decreasing mode."]
    Decrease = 2,
    #[doc = "3: Up-down mode."]
    UpDown   = 3,
}
impl From<TIMER_MOD> for u8 {
    #[inline(always)]
    fn from(variant: TIMER_MOD) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TIMER_MOD {
    type Ux = u8;
}
impl crate::IsEnum for TIMER_MOD {}
impl crate::FieldReader<TIMER_MOD> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TIMER_MOD {
        match self.bits {
            0 => TIMER_MOD::Freeze,
            1 => TIMER_MOD::Increase,
            2 => TIMER_MOD::Decrease,
            3 => TIMER_MOD::UpDown,
            _ => unreachable!(),
        }
    }
    #[doc = "Freeze timer."]
    #[inline(always)]
    pub fn is_freeze(&self) -> bool {
        *self == TIMER_MOD::Freeze
    }
    #[doc = "Increasing mode."]
    #[inline(always)]
    pub fn is_increase(&self) -> bool {
        *self == TIMER_MOD::Increase
    }
    #[doc = "Decreasing mode."]
    #[inline(always)]
    pub fn is_decrease(&self) -> bool {
        *self == TIMER_MOD::Decrease
    }
    #[doc = "Up-down mode."]
    #[inline(always)]
    pub fn is_up_down(&self) -> bool {
        *self == TIMER_MOD::UpDown
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, TIMER_MOD, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Freeze timer."]
    #[inline(always)]
    pub fn freeze(self) -> &'a mut REG::W {
        self.variant(TIMER_MOD::Freeze)
    }
    #[doc = "Increasing mode."]
    #[inline(always)]
    pub fn increase(self) -> &'a mut REG::W {
        self.variant(TIMER_MOD::Increase)
    }
    #[doc = "Decreasing mode."]
    #[inline(always)]
    pub fn decrease(self) -> &'a mut REG::W {
        self.variant(TIMER_MOD::Decrease)
    }
    #[doc = "Up-down mode."]
    #[inline(always)]
    pub fn up_down(self) -> &'a mut REG::W {
        self.variant(TIMER_MOD::UpDown)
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
    pub fn start(&self) -> crate::FieldReader<TIMER_START> {
        <crate::FieldReader<TIMER_START>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:4 - Configures the working mode of PWM timer%s.\\\\0: Freeze\\\\1: Increase mode\\\\2: Decrease mode\\\\3: Up-down mode"]
    #[inline(always)]
    pub fn mod_(&self) -> crate::FieldReader<TIMER_MOD> {
        <crate::FieldReader<TIMER_MOD>>::new(((self.bits >> 3) & 3) as u8)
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
    pub fn start(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 3, TIMER_START> {
        <crate::FieldWriter<'_, CFG1_SPEC, 3, TIMER_START>>::new(self, 0)
    }
    #[doc = "Bits 3:4 - Configures the working mode of PWM timer%s.\\\\0: Freeze\\\\1: Increase mode\\\\2: Decrease mode\\\\3: Up-down mode"]
    #[inline(always)]
    pub fn mod_(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 2, TIMER_MOD, crate::Safe> {
        <crate::FieldWriter<'_, CFG1_SPEC, 2, TIMER_MOD, crate::Safe>>::new(self, 3)
    }
}
#[doc = "`CFG1` register"]
pub struct CFG1_SPEC;
unsafe impl crate::RegisterSpec for CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
