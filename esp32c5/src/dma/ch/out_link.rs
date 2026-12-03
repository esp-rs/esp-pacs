#[doc = "Register `OUT_LINK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_LINK` writer"]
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
    #[doc = "Bit 3 - Represents the status of the transmit descriptor's FSM.\\\\0: Running\\\\1: Idle\\\\"]
    #[inline(always)]
    pub fn outlink_park(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to stop AHB_DMA's TX channel %s from transmitting data.\\\\0: Invalid. No effect\\\\1: Stop\\\\"]
    #[inline(always)]
    pub fn outlink_stop(&mut self) -> crate::BitWriter<'_, OUT_LINK_SPEC> {
        <crate::BitWriter<'_, OUT_LINK_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable AHB_DMA's TX channel %s for data transfer.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn outlink_start(&mut self) -> crate::BitWriter<'_, OUT_LINK_SPEC> {
        <crate::BitWriter<'_, OUT_LINK_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to restart TX channel %s for AHB_DMA transfer.\\\\0: Invalid. No effect\\\\1: Restart\\\\"]
    #[inline(always)]
    pub fn outlink_restart(&mut self) -> crate::BitWriter<'_, OUT_LINK_SPEC> {
        <crate::BitWriter<'_, OUT_LINK_SPEC>>::new(self, 2)
    }
}
#[doc = "`OUT_LINK` register"]
pub struct OUT_LINK_SPEC;
unsafe impl crate::RegisterSpec for OUT_LINK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
