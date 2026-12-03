#[doc = "Register `HWFC_CONF_SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HWFC_CONF_SYNC` writer"]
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
    #[doc = "Bits 3:7 - Configures the maximum number of data bytes that can be received during hardware flow control.\\\\Measurement unit: byte."]
    #[inline(always)]
    pub fn rx_flow_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bit 8 - Configures whether or not to enable the LP UART receiver.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rx_flow_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 3:7 - Configures the maximum number of data bytes that can be received during hardware flow control.\\\\Measurement unit: byte."]
    #[inline(always)]
    pub fn rx_flow_thrhd(&mut self) -> crate::FieldWriter<'_, HWFC_CONF_SYNC_SPEC, 5> {
        <crate::FieldWriter<'_, HWFC_CONF_SYNC_SPEC, 5>>::new(self, 3)
    }
    #[doc = "Bit 8 - Configures whether or not to enable the LP UART receiver.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rx_flow_en(&mut self) -> crate::BitWriter<'_, HWFC_CONF_SYNC_SPEC> {
        <crate::BitWriter<'_, HWFC_CONF_SYNC_SPEC>>::new(self, 8)
    }
}
#[doc = "`HWFC_CONF_SYNC` register"]
pub struct HWFC_CONF_SYNC_SPEC;
unsafe impl crate::RegisterSpec for HWFC_CONF_SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
