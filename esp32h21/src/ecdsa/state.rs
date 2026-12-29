#[doc = "Register `STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Represents the working status of the ECDSA accelerator.\\\\ 0: IDLE\\\\ 1: LOAD\\\\ 2: GAIN\\\\ 3: BUSY\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BUSY {
    #[doc = "0: Idle."]
    Idle = 0,
    #[doc = "1: Loading input data."]
    Load = 1,
    #[doc = "2: Getting result data."]
    Get  = 2,
    #[doc = "3: Busy computing."]
    Busy = 3,
}
impl From<BUSY> for u8 {
    #[inline(always)]
    fn from(variant: BUSY) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BUSY {
    type Ux = u8;
}
impl crate::IsEnum for BUSY {}
impl crate::FieldReader<BUSY> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BUSY {
        match self.bits {
            0 => BUSY::Idle,
            1 => BUSY::Load,
            2 => BUSY::Get,
            3 => BUSY::Busy,
            _ => unreachable!(),
        }
    }
    #[doc = "Idle."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == BUSY::Idle
    }
    #[doc = "Loading input data."]
    #[inline(always)]
    pub fn is_load(&self) -> bool {
        *self == BUSY::Load
    }
    #[doc = "Getting result data."]
    #[inline(always)]
    pub fn is_get(&self) -> bool {
        *self == BUSY::Get
    }
    #[doc = "Busy computing."]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == BUSY::Busy
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Represents the working status of the ECDSA accelerator.\\\\ 0: IDLE\\\\ 1: LOAD\\\\ 2: GAIN\\\\ 3: BUSY\\\\"]
    #[inline(always)]
    pub fn busy(&self) -> crate::FieldReader<BUSY> {
        <crate::FieldReader<BUSY>>::new((self.bits & 3) as u8)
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
