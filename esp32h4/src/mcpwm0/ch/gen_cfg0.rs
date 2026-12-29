#[doc = "Register `GEN_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GEN_CFG0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures source selection for PWM generator %s event_t0, take effect immediately.\\\\0: fault_event0\\\\1: fault_event1\\\\2: fault_event2\\\\3: sync_taken\\\\4: Invalid, Select nothing\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EVENT_SEL {
    #[doc = "0: fault_event0."]
    Fault0    = 0,
    #[doc = "1: fault_event1."]
    Fault1    = 1,
    #[doc = "2: fault_event2."]
    Fault2    = 2,
    #[doc = "3: sync_taken."]
    SyncTaken = 3,
    #[doc = "4: Selects nothing."]
    None      = 4,
}
impl From<EVENT_SEL> for u8 {
    #[inline(always)]
    fn from(variant: EVENT_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for EVENT_SEL {
    type Ux = u8;
}
impl crate::IsEnum for EVENT_SEL {}
impl crate::FieldReader<EVENT_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<EVENT_SEL> {
        match self.bits {
            0 => Some(EVENT_SEL::Fault0),
            1 => Some(EVENT_SEL::Fault1),
            2 => Some(EVENT_SEL::Fault2),
            3 => Some(EVENT_SEL::SyncTaken),
            4 => Some(EVENT_SEL::None),
            _ => None,
        }
    }
    #[doc = "fault_event0."]
    #[inline(always)]
    pub fn is_fault0(&self) -> bool {
        *self == EVENT_SEL::Fault0
    }
    #[doc = "fault_event1."]
    #[inline(always)]
    pub fn is_fault1(&self) -> bool {
        *self == EVENT_SEL::Fault1
    }
    #[doc = "fault_event2."]
    #[inline(always)]
    pub fn is_fault2(&self) -> bool {
        *self == EVENT_SEL::Fault2
    }
    #[doc = "sync_taken."]
    #[inline(always)]
    pub fn is_sync_taken(&self) -> bool {
        *self == EVENT_SEL::SyncTaken
    }
    #[doc = "Selects nothing."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == EVENT_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, EVENT_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "fault_event0."]
    #[inline(always)]
    pub fn fault0(self) -> &'a mut REG::W {
        self.variant(EVENT_SEL::Fault0)
    }
    #[doc = "fault_event1."]
    #[inline(always)]
    pub fn fault1(self) -> &'a mut REG::W {
        self.variant(EVENT_SEL::Fault1)
    }
    #[doc = "fault_event2."]
    #[inline(always)]
    pub fn fault2(self) -> &'a mut REG::W {
        self.variant(EVENT_SEL::Fault2)
    }
    #[doc = "sync_taken."]
    #[inline(always)]
    pub fn sync_taken(self) -> &'a mut REG::W {
        self.variant(EVENT_SEL::SyncTaken)
    }
    #[doc = "Selects nothing."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(EVENT_SEL::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Configures update method for PWM generator %s's active register.\\\\0: Immediately\\\\Bit0 is set to 1: TEZ\\\\Bit1 is set to 1: TEP\\\\Bit2 is set to 1: Sync\\\\Bit3 is set to 1: Disable the update"]
    #[inline(always)]
    pub fn gen_cfg_upmethod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:6 - Configures source selection for PWM generator %s event_t0, take effect immediately.\\\\0: fault_event0\\\\1: fault_event1\\\\2: fault_event2\\\\3: sync_taken\\\\4: Invalid, Select nothing"]
    #[inline(always)]
    pub fn gen_t0_sel(&self) -> crate::FieldReader<EVENT_SEL> {
        <crate::FieldReader<EVENT_SEL>>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 7:9 - Configures source selection for PWM generator %s event_t1, take effect immediately.\\\\0: fault_event0\\\\1: fault_event1\\\\2: fault_event2\\\\3: sync_taken\\\\4: Invalid, Select nothing"]
    #[inline(always)]
    pub fn gen_t1_sel(&self) -> crate::FieldReader<EVENT_SEL> {
        <crate::FieldReader<EVENT_SEL>>::new(((self.bits >> 7) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures update method for PWM generator %s's active register.\\\\0: Immediately\\\\Bit0 is set to 1: TEZ\\\\Bit1 is set to 1: TEP\\\\Bit2 is set to 1: Sync\\\\Bit3 is set to 1: Disable the update"]
    #[inline(always)]
    pub fn gen_cfg_upmethod(&mut self) -> crate::FieldWriter<'_, GEN_CFG0_SPEC, 4> {
        <crate::FieldWriter<'_, GEN_CFG0_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:6 - Configures source selection for PWM generator %s event_t0, take effect immediately.\\\\0: fault_event0\\\\1: fault_event1\\\\2: fault_event2\\\\3: sync_taken\\\\4: Invalid, Select nothing"]
    #[inline(always)]
    pub fn gen_t0_sel(&mut self) -> crate::FieldWriter<'_, GEN_CFG0_SPEC, 3, EVENT_SEL> {
        <crate::FieldWriter<'_, GEN_CFG0_SPEC, 3, EVENT_SEL>>::new(self, 4)
    }
    #[doc = "Bits 7:9 - Configures source selection for PWM generator %s event_t1, take effect immediately.\\\\0: fault_event0\\\\1: fault_event1\\\\2: fault_event2\\\\3: sync_taken\\\\4: Invalid, Select nothing"]
    #[inline(always)]
    pub fn gen_t1_sel(&mut self) -> crate::FieldWriter<'_, GEN_CFG0_SPEC, 3, EVENT_SEL> {
        <crate::FieldWriter<'_, GEN_CFG0_SPEC, 3, EVENT_SEL>>::new(self, 7)
    }
}
#[doc = "`GEN_CFG0` register"]
pub struct GEN_CFG0_SPEC;
unsafe impl crate::RegisterSpec for GEN_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
