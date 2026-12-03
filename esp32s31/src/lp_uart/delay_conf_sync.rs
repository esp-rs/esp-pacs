#[doc = "Register `DELAY_CONF_SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DELAY_CONF_SYNC` writer"]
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
    #[doc = "Bit 1 - Configures whether or not to add a turnaround delay of 1 bit before the start bit.\\\\ 0: Not add\\\\ 1: Add\\\\"]
    #[inline(always)]
    pub fn dl0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to add a turnaround delay of 1 bit after the stop bit.\\\\ 0: Not add\\\\ 1: Add\\\\"]
    #[inline(always)]
    pub fn dl1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - Configures whether or not to add a turnaround delay of 1 bit before the start bit.\\\\ 0: Not add\\\\ 1: Add\\\\"]
    #[inline(always)]
    pub fn dl0_en(&mut self) -> crate::BitWriter<'_, DELAY_CONF_SYNC_SPEC> {
        <crate::BitWriter<'_, DELAY_CONF_SYNC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to add a turnaround delay of 1 bit after the stop bit.\\\\ 0: Not add\\\\ 1: Add\\\\"]
    #[inline(always)]
    pub fn dl1_en(&mut self) -> crate::BitWriter<'_, DELAY_CONF_SYNC_SPEC> {
        <crate::BitWriter<'_, DELAY_CONF_SYNC_SPEC>>::new(self, 2)
    }
}
#[doc = "`DELAY_CONF_SYNC` register"]
pub struct DELAY_CONF_SYNC_SPEC;
unsafe impl crate::RegisterSpec for DELAY_CONF_SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
