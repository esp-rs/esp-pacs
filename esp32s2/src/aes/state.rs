#[doc = "Register `STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Stores the working status of the AES Accelerator. For details, see Table 3 for Typical AES working mode and Table 9 for DMA AES working mode. For typical AES; 0 = idle; 1 = busy. For DMA-AES; 0 = idle; 1 = busy; 2 = calculation_done.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum STATE {
    #[doc = "0: AES accelerator is idle (or completed in typical mode)."]
    Idle = 0,
    #[doc = "1: AES accelerator is busy."]
    Busy = 1,
    #[doc = "2: AES accelerator completed operation (DMA-AES mode)."]
    Done = 2,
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
    pub const fn variant(&self) -> Option<STATE> {
        match self.bits {
            0 => Some(STATE::Idle),
            1 => Some(STATE::Busy),
            2 => Some(STATE::Done),
            _ => None,
        }
    }
    #[doc = "AES accelerator is idle (or completed in typical mode)."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == STATE::Idle
    }
    #[doc = "AES accelerator is busy."]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == STATE::Busy
    }
    #[doc = "AES accelerator completed operation (DMA-AES mode)."]
    #[inline(always)]
    pub fn is_done(&self) -> bool {
        *self == STATE::Done
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Stores the working status of the AES Accelerator. For details, see Table 3 for Typical AES working mode and Table 9 for DMA AES working mode. For typical AES; 0 = idle; 1 = busy. For DMA-AES; 0 = idle; 1 = busy; 2 = calculation_done."]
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
