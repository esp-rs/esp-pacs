#[doc = "Register `SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYNC` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SYNC_OUT_SEL {
    #[doc = "0: Sync input."]
    SyncIn  = 0,
    #[doc = "1: Timer equals zero (TEZ)."]
    Tez     = 1,
    #[doc = "2: Timer equals period (TEP)."]
    Tep     = 2,
    #[doc = "3: Disable sync output (always 0)."]
    Disable = 3,
}
impl From<SYNC_OUT_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SYNC_OUT_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SYNC_OUT_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SYNC_OUT_SEL {}
impl crate::FieldReader<SYNC_OUT_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SYNC_OUT_SEL {
        match self.bits {
            0 => SYNC_OUT_SEL::SyncIn,
            1 => SYNC_OUT_SEL::Tez,
            2 => SYNC_OUT_SEL::Tep,
            3 => SYNC_OUT_SEL::Disable,
            _ => unreachable!(),
        }
    }
    #[doc = "Sync input."]
    #[inline(always)]
    pub fn is_sync_in(&self) -> bool {
        *self == SYNC_OUT_SEL::SyncIn
    }
    #[doc = "Timer equals zero (TEZ)."]
    #[inline(always)]
    pub fn is_tez(&self) -> bool {
        *self == SYNC_OUT_SEL::Tez
    }
    #[doc = "Timer equals period (TEP)."]
    #[inline(always)]
    pub fn is_tep(&self) -> bool {
        *self == SYNC_OUT_SEL::Tep
    }
    #[doc = "Disable sync output (always 0)."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == SYNC_OUT_SEL::Disable
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SYNC_OUT_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Sync input."]
    #[inline(always)]
    pub fn sync_in(self) -> &'a mut REG::W {
        self.variant(SYNC_OUT_SEL::SyncIn)
    }
    #[doc = "Timer equals zero (TEZ)."]
    #[inline(always)]
    pub fn tez(self) -> &'a mut REG::W {
        self.variant(SYNC_OUT_SEL::Tez)
    }
    #[doc = "Timer equals period (TEP)."]
    #[inline(always)]
    pub fn tep(self) -> &'a mut REG::W {
        self.variant(SYNC_OUT_SEL::Tep)
    }
    #[doc = "Disable sync output (always 0)."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut REG::W {
        self.variant(SYNC_OUT_SEL::Disable)
    }
}
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PHASE_DIRECTION {
    #[doc = "0: Increase direction."]
    Increase = 0,
    #[doc = "1: Decrease direction."]
    Decrease = 1,
}
impl From<PHASE_DIRECTION> for bool {
    #[inline(always)]
    fn from(variant: PHASE_DIRECTION) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PHASE_DIRECTION> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PHASE_DIRECTION {
        match self.bits {
            false => PHASE_DIRECTION::Increase,
            true => PHASE_DIRECTION::Decrease,
        }
    }
    #[doc = "Increase direction."]
    #[inline(always)]
    pub fn is_increase(&self) -> bool {
        *self == PHASE_DIRECTION::Increase
    }
    #[doc = "Decrease direction."]
    #[inline(always)]
    pub fn is_decrease(&self) -> bool {
        *self == PHASE_DIRECTION::Decrease
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PHASE_DIRECTION>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Increase direction."]
    #[inline(always)]
    pub fn increase(self) -> &'a mut REG::W {
        self.variant(PHASE_DIRECTION::Increase)
    }
    #[doc = "Decrease direction."]
    #[inline(always)]
    pub fn decrease(self) -> &'a mut REG::W {
        self.variant(PHASE_DIRECTION::Decrease)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn synci_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn synco_sel(&self) -> crate::FieldReader<SYNC_OUT_SEL> {
        <crate::FieldReader<SYNC_OUT_SEL>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:19"]
    #[inline(always)]
    pub fn phase(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0xffff) as u16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn phase_direction(&self) -> crate::BitReader<PHASE_DIRECTION> {
        <crate::BitReader<PHASE_DIRECTION>>::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn synci_en(&mut self) -> crate::BitWriter<'_, SYNC_SPEC> {
        <crate::BitWriter<'_, SYNC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sw(&mut self) -> crate::BitWriter<'_, SYNC_SPEC> {
        <crate::BitWriter<'_, SYNC_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn synco_sel(&mut self) -> crate::FieldWriter<'_, SYNC_SPEC, 2, SYNC_OUT_SEL, crate::Safe> {
        <crate::FieldWriter<'_, SYNC_SPEC, 2, SYNC_OUT_SEL, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bits 4:19"]
    #[inline(always)]
    pub fn phase(&mut self) -> crate::FieldWriter<'_, SYNC_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SYNC_SPEC, 16, u16>>::new(self, 4)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn phase_direction(&mut self) -> crate::BitWriter<'_, SYNC_SPEC, PHASE_DIRECTION> {
        <crate::BitWriter<'_, SYNC_SPEC, PHASE_DIRECTION>>::new(self, 20)
    }
}
#[doc = "`SYNC` register"]
pub struct SYNC_SPEC;
unsafe impl crate::RegisterSpec for SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
