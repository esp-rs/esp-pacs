#[doc = "Register `CAP_TIMER_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CAP_TIMER_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the selection of capture module sync input.\\\\0: None\\\\1: Timer0 sync_out\\\\2: Timer1 sync_out\\\\3: Timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\7: None\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SYNCI_SEL {
    #[doc = "0: No sync input selected."]
    None   = 0,
    #[doc = "1: PWM timer 0 sync out."]
    Timer0 = 1,
    #[doc = "2: PWM timer 1 sync out."]
    Timer1 = 2,
    #[doc = "3: PWM timer 2 sync out."]
    Timer2 = 3,
    #[doc = "4: SYNC0 from GPIO matrix."]
    Sync0  = 4,
    #[doc = "5: SYNC1 from GPIO matrix."]
    Sync1  = 5,
    #[doc = "6: SYNC2 from GPIO matrix."]
    Sync2  = 6,
}
impl From<SYNCI_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SYNCI_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SYNCI_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SYNCI_SEL {}
impl crate::FieldReader<SYNCI_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SYNCI_SEL> {
        match self.bits {
            0 => Some(SYNCI_SEL::None),
            1 => Some(SYNCI_SEL::Timer0),
            2 => Some(SYNCI_SEL::Timer1),
            3 => Some(SYNCI_SEL::Timer2),
            4 => Some(SYNCI_SEL::Sync0),
            5 => Some(SYNCI_SEL::Sync1),
            6 => Some(SYNCI_SEL::Sync2),
            _ => None,
        }
    }
    #[doc = "No sync input selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == SYNCI_SEL::None
    }
    #[doc = "PWM timer 0 sync out."]
    #[inline(always)]
    pub fn is_timer0(&self) -> bool {
        *self == SYNCI_SEL::Timer0
    }
    #[doc = "PWM timer 1 sync out."]
    #[inline(always)]
    pub fn is_timer1(&self) -> bool {
        *self == SYNCI_SEL::Timer1
    }
    #[doc = "PWM timer 2 sync out."]
    #[inline(always)]
    pub fn is_timer2(&self) -> bool {
        *self == SYNCI_SEL::Timer2
    }
    #[doc = "SYNC0 from GPIO matrix."]
    #[inline(always)]
    pub fn is_sync0(&self) -> bool {
        *self == SYNCI_SEL::Sync0
    }
    #[doc = "SYNC1 from GPIO matrix."]
    #[inline(always)]
    pub fn is_sync1(&self) -> bool {
        *self == SYNCI_SEL::Sync1
    }
    #[doc = "SYNC2 from GPIO matrix."]
    #[inline(always)]
    pub fn is_sync2(&self) -> bool {
        *self == SYNCI_SEL::Sync2
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, SYNCI_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No sync input selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(SYNCI_SEL::None)
    }
    #[doc = "PWM timer 0 sync out."]
    #[inline(always)]
    pub fn timer0(self) -> &'a mut REG::W {
        self.variant(SYNCI_SEL::Timer0)
    }
    #[doc = "PWM timer 1 sync out."]
    #[inline(always)]
    pub fn timer1(self) -> &'a mut REG::W {
        self.variant(SYNCI_SEL::Timer1)
    }
    #[doc = "PWM timer 2 sync out."]
    #[inline(always)]
    pub fn timer2(self) -> &'a mut REG::W {
        self.variant(SYNCI_SEL::Timer2)
    }
    #[doc = "SYNC0 from GPIO matrix."]
    #[inline(always)]
    pub fn sync0(self) -> &'a mut REG::W {
        self.variant(SYNCI_SEL::Sync0)
    }
    #[doc = "SYNC1 from GPIO matrix."]
    #[inline(always)]
    pub fn sync1(self) -> &'a mut REG::W {
        self.variant(SYNCI_SEL::Sync1)
    }
    #[doc = "SYNC2 from GPIO matrix."]
    #[inline(always)]
    pub fn sync2(self) -> &'a mut REG::W {
        self.variant(SYNCI_SEL::Sync2)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures whether or not to enable capture timer increment.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn cap_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable capture timer sync.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn cap_synci_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - Configures the selection of capture module sync input.\\\\0: None\\\\1: Timer0 sync_out\\\\2: Timer1 sync_out\\\\3: Timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\7: None"]
    #[inline(always)]
    pub fn cap_synci_sel(&self) -> crate::FieldReader<SYNCI_SEL> {
        <crate::FieldReader<SYNCI_SEL>>::new(((self.bits >> 2) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable capture timer increment.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn cap_timer_en(&mut self) -> crate::BitWriter<'_, CAP_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_TIMER_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable capture timer sync.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn cap_synci_en(&mut self) -> crate::BitWriter<'_, CAP_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_TIMER_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4 - Configures the selection of capture module sync input.\\\\0: None\\\\1: Timer0 sync_out\\\\2: Timer1 sync_out\\\\3: Timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\7: None"]
    #[inline(always)]
    pub fn cap_synci_sel(&mut self) -> crate::FieldWriter<'_, CAP_TIMER_CFG_SPEC, 3, SYNCI_SEL> {
        <crate::FieldWriter<'_, CAP_TIMER_CFG_SPEC, 3, SYNCI_SEL>>::new(self, 2)
    }
    #[doc = "Bit 5 - Configures the generation of a capture timer sync when reg_cap_synci_en is 1.\\\\0: Invalid, No effect\\\\1: Trigger a capture timer sync, capture timer is loaded with value in phase register"]
    #[inline(always)]
    pub fn cap_sync_sw(&mut self) -> crate::BitWriter<'_, CAP_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_TIMER_CFG_SPEC>>::new(self, 5)
    }
}
#[doc = "`CAP_TIMER_CFG` register"]
pub struct CAP_TIMER_CFG_SPEC;
unsafe impl crate::RegisterSpec for CAP_TIMER_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
