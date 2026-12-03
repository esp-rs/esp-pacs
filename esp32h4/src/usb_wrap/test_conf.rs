#[doc = "Register `TEST_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TEST_CONF` writer"]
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
    #[doc = "Bit 0 - Enable test of the USB pad."]
    #[inline(always)]
    pub fn test_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - USB pad oen in test."]
    #[inline(always)]
    pub fn test_usb_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - USB D+ tx value in test."]
    #[inline(always)]
    pub fn test_tx_dp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - USB D- tx value in test."]
    #[inline(always)]
    pub fn test_tx_dm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - USB differential rx value in test."]
    #[inline(always)]
    pub fn test_rx_rcv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - USB D+ rx value in test."]
    #[inline(always)]
    pub fn test_rx_dp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - USB D- rx value in test."]
    #[inline(always)]
    pub fn test_rx_dm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Enable test of the USB pad."]
    #[inline(always)]
    pub fn test_enable(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - USB pad oen in test."]
    #[inline(always)]
    pub fn test_usb_oe(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - USB D+ tx value in test."]
    #[inline(always)]
    pub fn test_tx_dp(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - USB D- tx value in test."]
    #[inline(always)]
    pub fn test_tx_dm(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 3)
    }
}
#[doc = "`TEST_CONF` register"]
pub struct TEST_CONF_SPEC;
unsafe impl crate::RegisterSpec for TEST_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
