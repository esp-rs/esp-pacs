#[doc = "Register `SWFC_CONF0_SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SWFC_CONF0_SYNC` writer"]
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
    #[doc = "Bits 0:7 - Configures the XON character for flow control."]
    #[inline(always)]
    pub fn xon_char(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Configures the XOFF character for flow control."]
    #[inline(always)]
    pub fn xoff_char(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - Configures whether the LP UART transmitter can send XON or XOFF characters when it is disabled.\\\\ 0: Cannot send\\\\ 1: Can send\\\\"]
    #[inline(always)]
    pub fn xon_xoff_still_send(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures whether or not to enable software flow control.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn sw_flow_con_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Configures whether or not to remove flow control characters from the received data.\\\\ 0: Not move\\\\ 1: Move\\\\"]
    #[inline(always)]
    pub fn xonoff_del(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Configures whether the transmitter continues to sending data.\\\\ 0: Not send\\\\ 1: Send\\\\"]
    #[inline(always)]
    pub fn force_xon(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Configures whether or not to stop the transmitter from sending data.\\\\ 0: Not stop\\\\ 1: Stop\\\\"]
    #[inline(always)]
    pub fn force_xoff(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Configures whether or not to send XON characters.\\\\ 0: Not send\\\\ 1: Send\\\\"]
    #[inline(always)]
    pub fn send_xon(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Configures whether or not to send XOFF characters.\\\\ 0: Not send\\\\ 1: Send\\\\"]
    #[inline(always)]
    pub fn send_xoff(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the XON character for flow control."]
    #[inline(always)]
    pub fn xon_char(&mut self) -> crate::FieldWriter<'_, SWFC_CONF0_SYNC_SPEC, 8> {
        <crate::FieldWriter<'_, SWFC_CONF0_SYNC_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Configures the XOFF character for flow control."]
    #[inline(always)]
    pub fn xoff_char(&mut self) -> crate::FieldWriter<'_, SWFC_CONF0_SYNC_SPEC, 8> {
        <crate::FieldWriter<'_, SWFC_CONF0_SYNC_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 16 - Configures whether the LP UART transmitter can send XON or XOFF characters when it is disabled.\\\\ 0: Cannot send\\\\ 1: Can send\\\\"]
    #[inline(always)]
    pub fn xon_xoff_still_send(&mut self) -> crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC> {
        <crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to enable software flow control.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn sw_flow_con_en(&mut self) -> crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC> {
        <crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Configures whether or not to remove flow control characters from the received data.\\\\ 0: Not move\\\\ 1: Move\\\\"]
    #[inline(always)]
    pub fn xonoff_del(&mut self) -> crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC> {
        <crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures whether the transmitter continues to sending data.\\\\ 0: Not send\\\\ 1: Send\\\\"]
    #[inline(always)]
    pub fn force_xon(&mut self) -> crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC> {
        <crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether or not to stop the transmitter from sending data.\\\\ 0: Not stop\\\\ 1: Stop\\\\"]
    #[inline(always)]
    pub fn force_xoff(&mut self) -> crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC> {
        <crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether or not to send XON characters.\\\\ 0: Not send\\\\ 1: Send\\\\"]
    #[inline(always)]
    pub fn send_xon(&mut self) -> crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC> {
        <crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures whether or not to send XOFF characters.\\\\ 0: Not send\\\\ 1: Send\\\\"]
    #[inline(always)]
    pub fn send_xoff(&mut self) -> crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC> {
        <crate::BitWriter<'_, SWFC_CONF0_SYNC_SPEC>>::new(self, 22)
    }
}
#[doc = "`SWFC_CONF0_SYNC` register"]
pub struct SWFC_CONF0_SYNC_SPEC;
unsafe impl crate::RegisterSpec for SWFC_CONF0_SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1311;
}
