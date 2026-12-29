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
#[doc = "Configures the selection of sync input for PWM timer0.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected\n\nValue on reset: 0"]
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
    #[doc = "Bits 0:2 - Configures the selection of sync input for PWM timer0.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer0_syncisel(&self) -> crate::FieldReader<TIMER_SYNCISEL> {
        <crate::FieldReader<TIMER_SYNCISEL>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Configures the selection of sync input for PWM timer1.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer1_syncisel(&self) -> crate::FieldReader<TIMER_SYNCISEL> {
        <crate::FieldReader<TIMER_SYNCISEL>>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - Configures the selection of sync input for PWM timer2.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer2_syncisel(&self) -> crate::FieldReader<TIMER_SYNCISEL> {
        <crate::FieldReader<TIMER_SYNCISEL>>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bit 9 - Configures whether or not to invert SYNC0 from GPIO matrix.\\\\0: Not invert\\\\1: Invert"]
    #[inline(always)]
    pub fn external_synci0_invert(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures whether or not to invert SYNC1 from GPIO matrix.\\\\0: Not invert\\\\1: Invert"]
    #[inline(always)]
    pub fn external_synci1_invert(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures whether or not to invert SYNC2 from GPIO matrix.\\\\0: Not invert\\\\1: Invert"]
    #[inline(always)]
    pub fn external_synci2_invert(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the selection of sync input for PWM timer0.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer0_syncisel(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3, TIMER_SYNCISEL> {
        <crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3, TIMER_SYNCISEL>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - Configures the selection of sync input for PWM timer1.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer1_syncisel(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3, TIMER_SYNCISEL> {
        <crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3, TIMER_SYNCISEL>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - Configures the selection of sync input for PWM timer2.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer2_syncisel(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3, TIMER_SYNCISEL> {
        <crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3, TIMER_SYNCISEL>>::new(self, 6)
    }
    #[doc = "Bit 9 - Configures whether or not to invert SYNC0 from GPIO matrix.\\\\0: Not invert\\\\1: Invert"]
    #[inline(always)]
    pub fn external_synci0_invert(&mut self) -> crate::BitWriter<'_, TIMER_SYNCI_CFG_SPEC> {
        <crate::BitWriter<'_, TIMER_SYNCI_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether or not to invert SYNC1 from GPIO matrix.\\\\0: Not invert\\\\1: Invert"]
    #[inline(always)]
    pub fn external_synci1_invert(&mut self) -> crate::BitWriter<'_, TIMER_SYNCI_CFG_SPEC> {
        <crate::BitWriter<'_, TIMER_SYNCI_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to invert SYNC2 from GPIO matrix.\\\\0: Not invert\\\\1: Invert"]
    #[inline(always)]
    pub fn external_synci2_invert(&mut self) -> crate::BitWriter<'_, TIMER_SYNCI_CFG_SPEC> {
        <crate::BitWriter<'_, TIMER_SYNCI_CFG_SPEC>>::new(self, 11)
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
