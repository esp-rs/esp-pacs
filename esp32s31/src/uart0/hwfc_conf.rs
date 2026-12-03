#[doc = "Register `HWFC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HWFC_CONF` writer"]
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
    #[doc = "Bits 0:7 - Configures the maximum number of data bytes that can be received during hardware flow control.\\\\Measurement unit: byte."]
    #[inline(always)]
    pub fn rx_flow_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Configures whether or not to enable the UART receiver.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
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
    #[doc = "Bits 0:7 - Configures the maximum number of data bytes that can be received during hardware flow control.\\\\Measurement unit: byte."]
    #[inline(always)]
    pub fn rx_flow_thrhd(&mut self) -> crate::FieldWriter<'_, HWFC_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, HWFC_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Configures whether or not to enable the UART receiver.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn rx_flow_en(&mut self) -> crate::BitWriter<'_, HWFC_CONF_SPEC> {
        <crate::BitWriter<'_, HWFC_CONF_SPEC>>::new(self, 8)
    }
}
#[doc = "`HWFC_CONF` register"]
pub struct HWFC_CONF_SPEC;
unsafe impl crate::RegisterSpec for HWFC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
