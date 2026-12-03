#[doc = "Register `TOUT_CONF_SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUT_CONF_SYNC` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable LP UART receiver's timeout function.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rx_tout_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to stop the idle status counter when hardware flow control is enabled.\\\\ 0: Invalid. No effect\\\\ 1: Stop\\\\"]
    #[inline(always)]
    pub fn rx_tout_flow_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:11 - Configures the amount of time that the bus can remain idle before timeout.\\\\ Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn rx_tout_thrhd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable LP UART receiver's timeout function.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rx_tout_en(&mut self) -> crate::BitWriter<'_, TOUT_CONF_SYNC_SPEC> {
        <crate::BitWriter<'_, TOUT_CONF_SYNC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to stop the idle status counter when hardware flow control is enabled.\\\\ 0: Invalid. No effect\\\\ 1: Stop\\\\"]
    #[inline(always)]
    pub fn rx_tout_flow_dis(&mut self) -> crate::BitWriter<'_, TOUT_CONF_SYNC_SPEC> {
        <crate::BitWriter<'_, TOUT_CONF_SYNC_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:11 - Configures the amount of time that the bus can remain idle before timeout.\\\\ Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn rx_tout_thrhd(&mut self) -> crate::FieldWriter<'_, TOUT_CONF_SYNC_SPEC, 10, u16> {
        <crate::FieldWriter<'_, TOUT_CONF_SYNC_SPEC, 10, u16>>::new(self, 2)
    }
}
#[doc = "`TOUT_CONF_SYNC` register"]
pub struct TOUT_CONF_SYNC_SPEC;
unsafe impl crate::RegisterSpec for TOUT_CONF_SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x28;
}
