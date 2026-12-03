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
    #[doc = "Bit 0 - 1: present, a message shall be transmitted. 0: absent"]
    #[inline(always)]
    pub fn tx_req(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1: present, if not already in progress, a pending transmission request is cancelled. 0: absent"]
    #[inline(always)]
    pub fn abort_tx(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1: released, the receive buffer, representing the message memory space in the RXFIFO is released. 0: no action"]
    #[inline(always)]
    pub fn release_buf(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - 1: clear, the data overrun status bit is cleared. 0: no action."]
    #[inline(always)]
    pub fn clear_data_overrun(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1: present, a message shall be transmitted and received simultaneously. 0: absent."]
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
