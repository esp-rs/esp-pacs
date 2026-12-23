#[doc = "Register `TIMER%s_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER%s_CFG0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the update method for active register of PWM timer%s period.\\\\0: Immediate\\\\1: TEZ\\\\2: Sync\\\\3: TEZ or sync\\\\TEZ here and below means timer equal zero event\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PERIOD_UPMETHOD {
    #[doc = "0: Update immediately."]
    Immediate = 0,
    #[doc = "1: Update on TEZ."]
    Tez       = 1,
    #[doc = "2: Update on sync."]
    Sync      = 2,
    #[doc = "3: Update on TEZ or sync."]
    TezOrSync = 3,
}
impl From<PERIOD_UPMETHOD> for u8 {
    #[inline(always)]
    fn from(variant: PERIOD_UPMETHOD) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PERIOD_UPMETHOD {
    type Ux = u8;
}
impl crate::IsEnum for PERIOD_UPMETHOD {}
impl crate::FieldReader<PERIOD_UPMETHOD> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PERIOD_UPMETHOD {
        match self.bits {
            0 => PERIOD_UPMETHOD::Immediate,
            1 => PERIOD_UPMETHOD::Tez,
            2 => PERIOD_UPMETHOD::Sync,
            3 => PERIOD_UPMETHOD::TezOrSync,
            _ => unreachable!(),
        }
    }
    #[doc = "Update immediately."]
    #[inline(always)]
    pub fn is_immediate(&self) -> bool {
        *self == PERIOD_UPMETHOD::Immediate
    }
    #[doc = "Update on TEZ."]
    #[inline(always)]
    pub fn is_tez(&self) -> bool {
        *self == PERIOD_UPMETHOD::Tez
    }
    #[doc = "Update on sync."]
    #[inline(always)]
    pub fn is_sync(&self) -> bool {
        *self == PERIOD_UPMETHOD::Sync
    }
    #[doc = "Update on TEZ or sync."]
    #[inline(always)]
    pub fn is_tez_or_sync(&self) -> bool {
        *self == PERIOD_UPMETHOD::TezOrSync
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, PERIOD_UPMETHOD, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Update immediately."]
    #[inline(always)]
    pub fn immediate(self) -> &'a mut REG::W {
        self.variant(PERIOD_UPMETHOD::Immediate)
    }
    #[doc = "Update on TEZ."]
    #[inline(always)]
    pub fn tez(self) -> &'a mut REG::W {
        self.variant(PERIOD_UPMETHOD::Tez)
    }
    #[doc = "Update on sync."]
    #[inline(always)]
    pub fn sync(self) -> &'a mut REG::W {
        self.variant(PERIOD_UPMETHOD::Sync)
    }
    #[doc = "Update on TEZ or sync."]
    #[inline(always)]
    pub fn tez_or_sync(self) -> &'a mut REG::W {
        self.variant(PERIOD_UPMETHOD::TezOrSync)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Configures the prescaler value of timer%s, so that the period of PT0_clk = Period of PWM_clk * (PWM_TIMER%s_PRESCALE + 1)"]
    #[inline(always)]
    pub fn timer_prescale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:23 - Configures the period shadow of PWM timer%s"]
    #[inline(always)]
    pub fn timer_period(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0xffff) as u16)
    }
    #[doc = "Bits 24:25 - Configures the update method for active register of PWM timer%s period.\\\\0: Immediate\\\\1: TEZ\\\\2: Sync\\\\3: TEZ or sync\\\\TEZ here and below means timer equal zero event"]
    #[inline(always)]
    pub fn timer_period_upmethod(&self) -> crate::FieldReader<PERIOD_UPMETHOD> {
        <crate::FieldReader<PERIOD_UPMETHOD>>::new(((self.bits >> 24) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the prescaler value of timer%s, so that the period of PT0_clk = Period of PWM_clk * (PWM_TIMER%s_PRESCALE + 1)"]
    #[inline(always)]
    pub fn timer_prescale(&mut self) -> crate::FieldWriter<'_, TIMER_CFG0_SPEC, 8> {
        <crate::FieldWriter<'_, TIMER_CFG0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:23 - Configures the period shadow of PWM timer%s"]
    #[inline(always)]
    pub fn timer_period(&mut self) -> crate::FieldWriter<'_, TIMER_CFG0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TIMER_CFG0_SPEC, 16, u16>>::new(self, 8)
    }
    #[doc = "Bits 24:25 - Configures the update method for active register of PWM timer%s period.\\\\0: Immediate\\\\1: TEZ\\\\2: Sync\\\\3: TEZ or sync\\\\TEZ here and below means timer equal zero event"]
    #[inline(always)]
    pub fn timer_period_upmethod(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMER_CFG0_SPEC, 2, PERIOD_UPMETHOD, crate::Safe> {
        <crate::FieldWriter<'_, TIMER_CFG0_SPEC, 2, PERIOD_UPMETHOD, crate::Safe>>::new(self, 24)
    }
}
#[doc = "`TIMER%s_CFG0` register"]
pub struct TIMER_CFG0_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff00;
}
