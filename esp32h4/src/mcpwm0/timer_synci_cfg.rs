#[doc = "Register `TIMER_SYNCI_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER_SYNCI_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the selection of sync input for PWM timer%s.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TIMER_SYNCISEL {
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
impl From<TIMER_SYNCISEL> for u8 {
    #[inline(always)]
    fn from(variant: TIMER_SYNCISEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TIMER_SYNCISEL {
    type Ux = u8;
}
impl crate::IsEnum for TIMER_SYNCISEL {}
impl crate::FieldReader<TIMER_SYNCISEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TIMER_SYNCISEL> {
        match self.bits {
            0 => Some(TIMER_SYNCISEL::None),
            1 => Some(TIMER_SYNCISEL::Timer0),
            2 => Some(TIMER_SYNCISEL::Timer1),
            3 => Some(TIMER_SYNCISEL::Timer2),
            4 => Some(TIMER_SYNCISEL::Sync0),
            5 => Some(TIMER_SYNCISEL::Sync1),
            6 => Some(TIMER_SYNCISEL::Sync2),
            _ => None,
        }
    }
    #[doc = "No sync input selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == TIMER_SYNCISEL::None
    }
    #[doc = "PWM timer 0 sync out."]
    #[inline(always)]
    pub fn is_timer0(&self) -> bool {
        *self == TIMER_SYNCISEL::Timer0
    }
    #[doc = "PWM timer 1 sync out."]
    #[inline(always)]
    pub fn is_timer1(&self) -> bool {
        *self == TIMER_SYNCISEL::Timer1
    }
    #[doc = "PWM timer 2 sync out."]
    #[inline(always)]
    pub fn is_timer2(&self) -> bool {
        *self == TIMER_SYNCISEL::Timer2
    }
    #[doc = "SYNC0 from GPIO matrix."]
    #[inline(always)]
    pub fn is_sync0(&self) -> bool {
        *self == TIMER_SYNCISEL::Sync0
    }
    #[doc = "SYNC1 from GPIO matrix."]
    #[inline(always)]
    pub fn is_sync1(&self) -> bool {
        *self == TIMER_SYNCISEL::Sync1
    }
    #[doc = "SYNC2 from GPIO matrix."]
    #[inline(always)]
    pub fn is_sync2(&self) -> bool {
        *self == TIMER_SYNCISEL::Sync2
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, TIMER_SYNCISEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No sync input selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(TIMER_SYNCISEL::None)
    }
    #[doc = "PWM timer 0 sync out."]
    #[inline(always)]
    pub fn timer0(self) -> &'a mut REG::W {
        self.variant(TIMER_SYNCISEL::Timer0)
    }
    #[doc = "PWM timer 1 sync out."]
    #[inline(always)]
    pub fn timer1(self) -> &'a mut REG::W {
        self.variant(TIMER_SYNCISEL::Timer1)
    }
    #[doc = "PWM timer 2 sync out."]
    #[inline(always)]
    pub fn timer2(self) -> &'a mut REG::W {
        self.variant(TIMER_SYNCISEL::Timer2)
    }
    #[doc = "SYNC0 from GPIO matrix."]
    #[inline(always)]
    pub fn sync0(self) -> &'a mut REG::W {
        self.variant(TIMER_SYNCISEL::Sync0)
    }
    #[doc = "SYNC1 from GPIO matrix."]
    #[inline(always)]
    pub fn sync1(self) -> &'a mut REG::W {
        self.variant(TIMER_SYNCISEL::Sync1)
    }
    #[doc = "SYNC2 from GPIO matrix."]
    #[inline(always)]
    pub fn sync2(self) -> &'a mut REG::W {
        self.variant(TIMER_SYNCISEL::Sync2)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Configures the selection of sync input for PWM timer(0-2).\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_SYNCISEL` field.</div>"]
    #[inline(always)]
    pub fn timer_syncisel(&self, n: u8) -> crate::FieldReader<TIMER_SYNCISEL> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::FieldReader<TIMER_SYNCISEL>>::new(((self.bits >> (n * 3)) & 7) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures the selection of sync input for PWM timer(0-2).\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer_syncisel_iter(
        &self,
    ) -> crate::FieldArrayIter<u32, crate::FieldReader<TIMER_SYNCISEL>> {
        crate::FieldArrayIter::new(self.bits, 0, 3, 7, 3)
    }
    #[doc = "Configures whether or not to invert SYNC(0-2) from GPIO matrix.\\\\0: Not invert\\\\1: Invert"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `EXTERNAL_SYNCI0_INVERT` field.</div>"]
    #[inline(always)]
    pub fn external_synci_invert(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 9)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to invert SYNC(0-2) from GPIO matrix.\\\\0: Not invert\\\\1: Invert"]
    #[inline(always)]
    pub fn external_synci_invert_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 9, 1, 1, 3)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Configures the selection of sync input for PWM timer(0-2).\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_SYNCISEL` field.</div>"]
    #[inline(always)]
    pub fn timer_syncisel(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3, TIMER_SYNCISEL> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3, TIMER_SYNCISEL>>::new(self, n * 3)
    }
    #[doc = "Configures whether or not to invert SYNC(0-2) from GPIO matrix.\\\\0: Not invert\\\\1: Invert"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `EXTERNAL_SYNCI0_INVERT` field.</div>"]
    #[inline(always)]
    pub fn external_synci_invert(&mut self, n: u8) -> crate::BitWriter<'_, TIMER_SYNCI_CFG_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, TIMER_SYNCI_CFG_SPEC>>::new(self, n + 9)
    }
}
#[doc = "`TIMER_SYNCI_CFG` register"]
pub struct TIMER_SYNCI_CFG_SPEC;
unsafe impl crate::RegisterSpec for TIMER_SYNCI_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
