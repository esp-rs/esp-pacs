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
    pub fn timer_synco_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:19 - Configures the phase for timer%s reload on sync event."]
    #[inline(always)]
    pub fn timer_phase(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0xffff) as u16)
    }
    #[doc = "Bit 20 - Configures the PWM timer%s's direction when timer%s mode is up-down mode.\\\\0: Increase\\\\1: Decrease"]
    #[inline(always)]
    pub fn timer_phase_direction(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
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
    pub fn timer_synco_sel(&mut self) -> crate::FieldWriter<'_, TIMER_SYNC_SPEC, 2> {
        <crate::FieldWriter<'_, TIMER_SYNC_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:19 - Configures the phase for timer%s reload on sync event."]
    #[inline(always)]
    pub fn timer_phase(&mut self) -> crate::FieldWriter<'_, TIMER_SYNC_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TIMER_SYNC_SPEC, 16, u16>>::new(self, 4)
    }
    #[doc = "Bit 20 - Configures the PWM timer%s's direction when timer%s mode is up-down mode.\\\\0: Increase\\\\1: Decrease"]
    #[inline(always)]
    pub fn timer_phase_direction(&mut self) -> crate::BitWriter<'_, TIMER_SYNC_SPEC> {
        <crate::BitWriter<'_, TIMER_SYNC_SPEC>>::new(self, 20)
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
