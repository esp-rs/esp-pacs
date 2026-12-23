#[doc = "Register `STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "The state of HUK Generator. 0: IDLE. 1: LOAD. 2: GAIN. 3: BUSY.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum STATE {
    #[doc = "0: HUK generator is idle."]
    Idle = 0,
    #[doc = "1: Waiting to load HUK information."]
    Load = 1,
    #[doc = "2: Waiting to read generated HUK information."]
    Gain = 2,
    #[doc = "3: HUK operation in progress."]
    Busy = 3,
}
impl From<STATE> for u8 {
    #[inline(always)]
    fn from(variant: STATE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for STATE {
    type Ux = u8;
}
impl crate::IsEnum for STATE {}
impl crate::FieldReader<STATE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> STATE {
        match self.bits {
            0 => STATE::Idle,
            1 => STATE::Load,
            2 => STATE::Gain,
            3 => STATE::Busy,
            _ => unreachable!(),
        }
    }
    #[doc = "HUK generator is idle."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == STATE::Idle
    }
    #[doc = "Waiting to load HUK information."]
    #[inline(always)]
    pub fn is_load(&self) -> bool {
        *self == STATE::Load
    }
    #[doc = "Waiting to read generated HUK information."]
    #[inline(always)]
    pub fn is_gain(&self) -> bool {
        *self == STATE::Gain
    }
    #[doc = "HUK operation in progress."]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == STATE::Busy
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - The state of HUK Generator. 0: IDLE. 1: LOAD. 2: GAIN. 3: BUSY."]
    #[inline(always)]
    pub fn state(&self) -> crate::FieldReader<STATE> {
        <crate::FieldReader<STATE>>::new((self.bits & 3) as u8)
    }
}
#[doc = "`STATE` register"]
pub struct STATE_SPEC;
unsafe impl crate::RegisterSpec for STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
