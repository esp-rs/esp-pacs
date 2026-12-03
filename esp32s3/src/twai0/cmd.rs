#[doc = "Register `CMD` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set the bit to 1 to allow the driving nodes start transmission."]
    #[inline(always)]
    pub fn tx_req(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set the bit to 1 to cancel a pending transmission request."]
    #[inline(always)]
    pub fn abort_tx(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set the bit to 1 to release the RX buffer."]
    #[inline(always)]
    pub fn release_buf(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set the bit to 1 to clear the data overrun status bit."]
    #[inline(always)]
    pub fn clr_overrun(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Self reception request command. Set the bit to 1 to allow a message be transmitted and received simultaneously."]
    #[inline(always)]
    pub fn self_rx_req(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 4)
    }
}
#[doc = "`CMD` register"]
pub struct CMD_SPEC;
unsafe impl crate::RegisterSpec for CMD_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
