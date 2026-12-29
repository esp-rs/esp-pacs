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
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SYNC_IN_SEL {
    #[doc = "0: No sync input selected."]
    None   = 0,
    #[doc = "1: PWM timer 0 sync output."]
    Timer0 = 1,
    #[doc = "2: PWM timer 1 sync output."]
    Timer1 = 2,
    #[doc = "3: PWM timer 2 sync output."]
    Timer2 = 3,
    #[doc = "4: SYNC0 from GPIO matrix."]
    Sync0  = 4,
    #[doc = "5: SYNC1 from GPIO matrix."]
    Sync1  = 5,
    #[doc = "6: SYNC2 from GPIO matrix."]
    Sync2  = 6,
}
impl From<SYNC_IN_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SYNC_IN_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SYNC_IN_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SYNC_IN_SEL {}
impl crate::FieldReader<SYNC_IN_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SYNC_IN_SEL> {
        match self.bits {
            0 => Some(SYNC_IN_SEL::None),
            1 => Some(SYNC_IN_SEL::Timer0),
            2 => Some(SYNC_IN_SEL::Timer1),
            3 => Some(SYNC_IN_SEL::Timer2),
            4 => Some(SYNC_IN_SEL::Sync0),
            5 => Some(SYNC_IN_SEL::Sync1),
            6 => Some(SYNC_IN_SEL::Sync2),
            _ => None,
        }
    }
    #[doc = "No sync input selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == SYNC_IN_SEL::None
    }
    #[doc = "PWM timer 0 sync output."]
    #[inline(always)]
    pub fn is_timer0(&self) -> bool {
        *self == SYNC_IN_SEL::Timer0
    }
    #[doc = "PWM timer 1 sync output."]
    #[inline(always)]
    pub fn is_timer1(&self) -> bool {
        *self == SYNC_IN_SEL::Timer1
    }
    #[doc = "PWM timer 2 sync output."]
    #[inline(always)]
    pub fn is_timer2(&self) -> bool {
        *self == SYNC_IN_SEL::Timer2
    }
    #[doc = "SYNC0 from GPIO matrix."]
    #[inline(always)]
    pub fn is_sync0(&self) -> bool {
        *self == SYNC_IN_SEL::Sync0
    }
    #[doc = "SYNC1 from GPIO matrix."]
    #[inline(always)]
    pub fn is_sync1(&self) -> bool {
        *self == SYNC_IN_SEL::Sync1
    }
    #[doc = "SYNC2 from GPIO matrix."]
    #[inline(always)]
    pub fn is_sync2(&self) -> bool {
        *self == SYNC_IN_SEL::Sync2
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, SYNC_IN_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No sync input selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(SYNC_IN_SEL::None)
    }
    #[doc = "PWM timer 0 sync output."]
    #[inline(always)]
    pub fn timer0(self) -> &'a mut REG::W {
        self.variant(SYNC_IN_SEL::Timer0)
    }
    #[doc = "PWM timer 1 sync output."]
    #[inline(always)]
    pub fn timer1(self) -> &'a mut REG::W {
        self.variant(SYNC_IN_SEL::Timer1)
    }
    #[doc = "PWM timer 2 sync output."]
    #[inline(always)]
    pub fn timer2(self) -> &'a mut REG::W {
        self.variant(SYNC_IN_SEL::Timer2)
    }
    #[doc = "SYNC0 from GPIO matrix."]
    #[inline(always)]
    pub fn sync0(self) -> &'a mut REG::W {
        self.variant(SYNC_IN_SEL::Sync0)
    }
    #[doc = "SYNC1 from GPIO matrix."]
    #[inline(always)]
    pub fn sync1(self) -> &'a mut REG::W {
        self.variant(SYNC_IN_SEL::Sync1)
    }
    #[doc = "SYNC2 from GPIO matrix."]
    #[inline(always)]
    pub fn sync2(self) -> &'a mut REG::W {
        self.variant(SYNC_IN_SEL::Sync2)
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
    pub fn timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn synci_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn synci_sel(&self) -> crate::FieldReader<SYNC_IN_SEL> {
        <crate::FieldReader<SYNC_IN_SEL>>::new(((self.bits >> 2) & 7) as u8)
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
    pub fn timer_en(&mut self) -> crate::BitWriter<'_, CAP_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_TIMER_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn synci_en(&mut self) -> crate::BitWriter<'_, CAP_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_TIMER_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn synci_sel(&mut self) -> crate::FieldWriter<'_, CAP_TIMER_CFG_SPEC, 3, SYNC_IN_SEL> {
        <crate::FieldWriter<'_, CAP_TIMER_CFG_SPEC, 3, SYNC_IN_SEL>>::new(self, 2)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn sync_sw(&mut self) -> crate::BitWriter<'_, CAP_TIMER_CFG_SPEC> {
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
