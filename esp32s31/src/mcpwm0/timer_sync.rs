#[doc = "Register `TIMER%s_SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER%s_SYNC` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the selection of PWM timer%s sync_out.\\\\0: Sync_in\\\\1: TEZ\\\\2: TEP\\\\3: Invalid, sync_out selects noting\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SYNCO_SEL {
    #[doc = "0: Forward sync input."]
    SyncIn = 0,
    #[doc = "1: Generate sync out on TEZ."]
    Tez    = 1,
    #[doc = "2: Generate sync out on TEP."]
    Tep    = 2,
    #[doc = "3: Disable sync out."]
    None   = 3,
}
impl From<SYNCO_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SYNCO_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SYNCO_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SYNCO_SEL {}
impl crate::FieldReader<SYNCO_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SYNCO_SEL {
        match self.bits {
            0 => SYNCO_SEL::SyncIn,
            1 => SYNCO_SEL::Tez,
            2 => SYNCO_SEL::Tep,
            3 => SYNCO_SEL::None,
            _ => unreachable!(),
        }
    }
    #[doc = "Forward sync input."]
    #[inline(always)]
    pub fn is_sync_in(&self) -> bool {
        *self == SYNCO_SEL::SyncIn
    }
    #[doc = "Generate sync out on TEZ."]
    #[inline(always)]
    pub fn is_tez(&self) -> bool {
        *self == SYNCO_SEL::Tez
    }
    #[doc = "Generate sync out on TEP."]
    #[inline(always)]
    pub fn is_tep(&self) -> bool {
        *self == SYNCO_SEL::Tep
    }
    #[doc = "Disable sync out."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == SYNCO_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SYNCO_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Forward sync input."]
    #[inline(always)]
    pub fn sync_in(self) -> &'a mut REG::W {
        self.variant(SYNCO_SEL::SyncIn)
    }
    #[doc = "Generate sync out on TEZ."]
    #[inline(always)]
    pub fn tez(self) -> &'a mut REG::W {
        self.variant(SYNCO_SEL::Tez)
    }
    #[doc = "Generate sync out on TEP."]
    #[inline(always)]
    pub fn tep(self) -> &'a mut REG::W {
        self.variant(SYNCO_SEL::Tep)
    }
    #[doc = "Disable sync out."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(SYNCO_SEL::None)
    }
}
#[doc = "Configures the PWM timer%s's direction when timer%s mode is up-down mode.\\\\0: Increase\\\\1: Decrease\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PHASE_DIRECTION {
    #[doc = "0: Count up on phase reload in up-down mode."]
    Increase = 0,
    #[doc = "1: Count down on phase reload in up-down mode."]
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
    #[doc = "Count up on phase reload in up-down mode."]
    #[inline(always)]
    pub fn is_increase(&self) -> bool {
        *self == PHASE_DIRECTION::Increase
    }
    #[doc = "Count down on phase reload in up-down mode."]
    #[inline(always)]
    pub fn is_decrease(&self) -> bool {
        *self == PHASE_DIRECTION::Decrease
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PHASE_DIRECTION>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Count up on phase reload in up-down mode."]
    #[inline(always)]
    pub fn increase(self) -> &'a mut REG::W {
        self.variant(PHASE_DIRECTION::Increase)
    }
    #[doc = "Count down on phase reload in up-down mode."]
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
    #[doc = "Bit 0 - Configures whether or not to enable timer%s reloading with phase on sync input event is enabled.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn timer_synci_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures the generation of software sync. Toggling this bit will trigger a software sync."]
    #[inline(always)]
    pub fn sw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Configures the selection of PWM timer%s sync_out.\\\\0: Sync_in\\\\1: TEZ\\\\2: TEP\\\\3: Invalid, sync_out selects noting"]
    #[inline(always)]
    pub fn timer_synco_sel(&self) -> crate::FieldReader<SYNCO_SEL> {
        <crate::FieldReader<SYNCO_SEL>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:19 - Configures the phase for timer%s reload on sync event."]
    #[inline(always)]
    pub fn timer_phase(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0xffff) as u16)
    }
    #[doc = "Bit 20 - Configures the PWM timer%s's direction when timer%s mode is up-down mode.\\\\0: Increase\\\\1: Decrease"]
    #[inline(always)]
    pub fn timer_phase_direction(&self) -> crate::BitReader<PHASE_DIRECTION> {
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
    #[doc = "Bit 0 - Configures whether or not to enable timer%s reloading with phase on sync input event is enabled.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn timer_synci_en(&mut self) -> crate::BitWriter<'_, TIMER_SYNC_SPEC> {
        <crate::BitWriter<'_, TIMER_SYNC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures the generation of software sync. Toggling this bit will trigger a software sync."]
    #[inline(always)]
    pub fn sw(&mut self) -> crate::BitWriter<'_, TIMER_SYNC_SPEC> {
        <crate::BitWriter<'_, TIMER_SYNC_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - Configures the selection of PWM timer%s sync_out.\\\\0: Sync_in\\\\1: TEZ\\\\2: TEP\\\\3: Invalid, sync_out selects noting"]
    #[inline(always)]
    pub fn timer_synco_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMER_SYNC_SPEC, 2, SYNCO_SEL, crate::Safe> {
        <crate::FieldWriter<'_, TIMER_SYNC_SPEC, 2, SYNCO_SEL, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bits 4:19 - Configures the phase for timer%s reload on sync event."]
    #[inline(always)]
    pub fn timer_phase(&mut self) -> crate::FieldWriter<'_, TIMER_SYNC_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TIMER_SYNC_SPEC, 16, u16>>::new(self, 4)
    }
    #[doc = "Bit 20 - Configures the PWM timer%s's direction when timer%s mode is up-down mode.\\\\0: Increase\\\\1: Decrease"]
    #[inline(always)]
    pub fn timer_phase_direction(
        &mut self,
    ) -> crate::BitWriter<'_, TIMER_SYNC_SPEC, PHASE_DIRECTION> {
        <crate::BitWriter<'_, TIMER_SYNC_SPEC, PHASE_DIRECTION>>::new(self, 20)
    }
}
#[doc = "`TIMER%s_SYNC` register"]
pub struct TIMER_SYNC_SPEC;
unsafe impl crate::RegisterSpec for TIMER_SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
