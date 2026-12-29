#[doc = "Register `STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "The status bits of ECDSA Accelerator. ECDSA is at 0: IDLE, 1: LOAD, 2: GET, 3: BUSY state.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BUSY {
    #[doc = "0: ECDSA accelerator is idle."]
    Idle = 0,
    #[doc = "1: ECDSA accelerator is in load state."]
    Load = 1,
    #[doc = "2: ECDSA accelerator is in get (gain) state."]
    Get  = 2,
    #[doc = "3: ECDSA accelerator is busy."]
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
    #[doc = "ECDSA accelerator is idle."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == BUSY::Idle
    }
    #[doc = "ECDSA accelerator is in load state."]
    #[inline(always)]
    pub fn is_load(&self) -> bool {
        *self == BUSY::Load
    }
    #[doc = "ECDSA accelerator is in get (gain) state."]
    #[inline(always)]
    pub fn is_get(&self) -> bool {
        *self == BUSY::Get
    }
    #[doc = "ECDSA accelerator is busy."]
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
    #[doc = "Bits 0:1 - The status bits of ECDSA Accelerator. ECDSA is at 0: IDLE, 1: LOAD, 2: GET, 3: BUSY state."]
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
