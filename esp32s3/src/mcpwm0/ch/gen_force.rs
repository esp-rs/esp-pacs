#[doc = "Register `GEN_FORCE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GEN_FORCE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Continuous software force mode for PWM0A. 0: disabled, 1: low, 2: high, 3: disabled\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FORCE_MODE {
    #[doc = "0: Force disabled."]
    Disabled = 0,
    #[doc = "1: Force low."]
    Low      = 1,
    #[doc = "2: Force high."]
    High     = 2,
}
impl From<FORCE_MODE> for u8 {
    #[inline(always)]
    fn from(variant: FORCE_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FORCE_MODE {
    type Ux = u8;
}
impl crate::IsEnum for FORCE_MODE {}
impl crate::FieldReader<FORCE_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FORCE_MODE> {
        match self.bits {
            0 => Some(FORCE_MODE::Disabled),
            1 => Some(FORCE_MODE::Low),
            2 => Some(FORCE_MODE::High),
            _ => None,
        }
    }
    #[doc = "Force disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == FORCE_MODE::Disabled
    }
    #[doc = "Force low."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == FORCE_MODE::Low
    }
    #[doc = "Force high."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == FORCE_MODE::High
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, FORCE_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Force disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut REG::W {
        self.variant(FORCE_MODE::Disabled)
    }
    #[doc = "Force low."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(FORCE_MODE::Low)
    }
    #[doc = "Force high."]
    #[inline(always)]
    pub fn high(self) -> &'a mut REG::W {
        self.variant(FORCE_MODE::High)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - Updating method for continuous software force of PWM generator0. When all bits are set to 0: immediately, when bit0 is set to 1: TEZ,,when bit1 is set to 1: TEP, when bit2 is set to 1: TEA, when bit3 is set to 1: TEB, when bit4 is set to 1: sync, when bit5 is set to 1: disable update. (TEA/B here and below means an event generated when the timer's value equals to that of register A/B.)"]
    #[inline(always)]
    pub fn cntuforce_upmethod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:7 - Continuous software force mode for PWM0A. 0: disabled, 1: low, 2: high, 3: disabled"]
    #[inline(always)]
    pub fn a_cntuforce_mode(&self) -> crate::FieldReader<FORCE_MODE> {
        <crate::FieldReader<FORCE_MODE>>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Continuous software force mode for PWM0B. 0: disabled, 1: low, 2: high, 3: disabled"]
    #[inline(always)]
    pub fn b_cntuforce_mode(&self) -> crate::FieldReader<FORCE_MODE> {
        <crate::FieldReader<FORCE_MODE>>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Trigger of non-continuous immediate software-force event for PWM0A, a toggle will trigger a force event."]
    #[inline(always)]
    pub fn a_nciforce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12 - non-continuous immediate software force mode for PWM0A, 0: disabled, 1: low, 2: high, 3: disabled"]
    #[inline(always)]
    pub fn a_nciforce_mode(&self) -> crate::FieldReader<FORCE_MODE> {
        <crate::FieldReader<FORCE_MODE>>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13 - Trigger of non-continuous immediate software-force event for PWM0B, a toggle will trigger a force event."]
    #[inline(always)]
    pub fn b_nciforce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:15 - non-continuous immediate software force mode for PWM0B, 0: disabled, 1: low, 2: high, 3: disabled"]
    #[inline(always)]
    pub fn b_nciforce_mode(&self) -> crate::FieldReader<FORCE_MODE> {
        <crate::FieldReader<FORCE_MODE>>::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Updating method for continuous software force of PWM generator0. When all bits are set to 0: immediately, when bit0 is set to 1: TEZ,,when bit1 is set to 1: TEP, when bit2 is set to 1: TEA, when bit3 is set to 1: TEB, when bit4 is set to 1: sync, when bit5 is set to 1: disable update. (TEA/B here and below means an event generated when the timer's value equals to that of register A/B.)"]
    #[inline(always)]
    pub fn cntuforce_upmethod(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 6> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:7 - Continuous software force mode for PWM0A. 0: disabled, 1: low, 2: high, 3: disabled"]
    #[inline(always)]
    pub fn a_cntuforce_mode(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 2, FORCE_MODE> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 2, FORCE_MODE>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Continuous software force mode for PWM0B. 0: disabled, 1: low, 2: high, 3: disabled"]
    #[inline(always)]
    pub fn b_cntuforce_mode(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 2, FORCE_MODE> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 2, FORCE_MODE>>::new(self, 8)
    }
    #[doc = "Bit 10 - Trigger of non-continuous immediate software-force event for PWM0A, a toggle will trigger a force event."]
    #[inline(always)]
    pub fn a_nciforce(&mut self) -> crate::BitWriter<'_, GEN_FORCE_SPEC> {
        <crate::BitWriter<'_, GEN_FORCE_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:12 - non-continuous immediate software force mode for PWM0A, 0: disabled, 1: low, 2: high, 3: disabled"]
    #[inline(always)]
    pub fn a_nciforce_mode(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 2, FORCE_MODE> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 2, FORCE_MODE>>::new(self, 11)
    }
    #[doc = "Bit 13 - Trigger of non-continuous immediate software-force event for PWM0B, a toggle will trigger a force event."]
    #[inline(always)]
    pub fn b_nciforce(&mut self) -> crate::BitWriter<'_, GEN_FORCE_SPEC> {
        <crate::BitWriter<'_, GEN_FORCE_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:15 - non-continuous immediate software force mode for PWM0B, 0: disabled, 1: low, 2: high, 3: disabled"]
    #[inline(always)]
    pub fn b_nciforce_mode(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 2, FORCE_MODE> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 2, FORCE_MODE>>::new(self, 14)
    }
}
#[doc = "`GEN_FORCE` register"]
pub struct GEN_FORCE_SPEC;
unsafe impl crate::RegisterSpec for GEN_FORCE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x20;
}
