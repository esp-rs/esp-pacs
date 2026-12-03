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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Configures the selection of sync input for PWM timer0.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer0_syncisel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Configures the selection of sync input for PWM timer1.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer1_syncisel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - Configures the selection of sync input for PWM timer2.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer2_syncisel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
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
    pub fn timer0_syncisel(&mut self) -> crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - Configures the selection of sync input for PWM timer1.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer1_syncisel(&mut self) -> crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - Configures the selection of sync input for PWM timer2.\\\\1: PWM timer0 sync_out\\\\2: PWM timer1 sync_out\\\\3: PWM timer2 sync_out\\\\4: SYNC0 from GPIO matrix\\\\5: SYNC1 from GPIO matrix\\\\6: SYNC2 from GPIO matrix\\\\Other values: No sync input selected"]
    #[inline(always)]
    pub fn timer2_syncisel(&mut self) -> crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, TIMER_SYNCI_CFG_SPEC, 3>>::new(self, 6)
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
