#[doc = "Register `IN_LINK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_LINK` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to return to current receive descriptor's address when there are some errors in current receiving data.\\\\0: Not return\\\\1: Return\\\\"]
    #[inline(always)]
    pub fn inlink_auto_ret(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - Represents the status of the receive descriptor's FSM.\\\\0: Running\\\\1: Idle\\\\"]
    #[inline(always)]
    pub fn inlink_park(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to return to current receive descriptor's address when there are some errors in current receiving data.\\\\0: Not return\\\\1: Return\\\\"]
    #[inline(always)]
    pub fn inlink_auto_ret(&mut self) -> crate::BitWriter<'_, IN_LINK_SPEC> {
        <crate::BitWriter<'_, IN_LINK_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to stop AHB_DMA's RX channel %s from receiving data.\\\\0: Invalid. No effect\\\\1: Stop\\\\"]
    #[inline(always)]
    pub fn inlink_stop(&mut self) -> crate::BitWriter<'_, IN_LINK_SPEC> {
        <crate::BitWriter<'_, IN_LINK_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable AHB_DMA's RX channel %s for data transfer.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn inlink_start(&mut self) -> crate::BitWriter<'_, IN_LINK_SPEC> {
        <crate::BitWriter<'_, IN_LINK_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to restart RX channel %s for AHB_DMA transfer.\\\\0: Invalid. No effect\\\\1: Restart\\\\"]
    #[inline(always)]
    pub fn inlink_restart(&mut self) -> crate::BitWriter<'_, IN_LINK_SPEC> {
        <crate::BitWriter<'_, IN_LINK_SPEC>>::new(self, 3)
    }
}
#[doc = "`IN_LINK` register"]
pub struct IN_LINK_SPEC;
unsafe impl crate::RegisterSpec for IN_LINK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x11;
}
