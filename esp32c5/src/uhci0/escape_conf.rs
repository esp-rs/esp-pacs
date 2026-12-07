#[doc = "Register `ESCAPE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ESCAPE_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to decode character 0xC0 when DMA receives data.\\\\ 0: Not decode\\\\ 1: Decode\\\\"]
    #[inline(always)]
    pub fn tx_c0_esc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to decode character 0xDB when DMA receives data.\\\\ 0: Not decode\\\\ 1: Decode\\\\"]
    #[inline(always)]
    pub fn tx_db_esc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to decode flow control character 0x11 when DMA receives data.\\\\ 0: Not decode\\\\ 1: Decode\\\\"]
    #[inline(always)]
    pub fn tx_11_esc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to decode flow control character 0x13 when DMA receives data.\\\\ 0: Not decode\\\\ 1: Decode\\\\"]
    #[inline(always)]
    pub fn tx_13_esc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to replace 0xC0 by special characters when DMA sends data.\\\\ 0: Not replace\\\\ 1: Replace\\\\"]
    #[inline(always)]
    pub fn rx_c0_esc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to replace 0xDB by special characters when DMA sends data.\\\\ 0: Not replace\\\\ 1: Replace\\\\"]
    #[inline(always)]
    pub fn rx_db_esc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to replace flow control character 0x11 by special characters when DMA sends data.\\\\ 0: Not replace\\\\ 1: Replace\\\\"]
    #[inline(always)]
    pub fn rx_11_esc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to replace flow control character 0x13 by special characters when DMA sends data.\\\\ 0: Not replace\\\\ 1: Replace\\\\"]
    #[inline(always)]
    pub fn rx_13_esc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to decode character 0xC0 when DMA receives data.\\\\ 0: Not decode\\\\ 1: Decode\\\\"]
    #[inline(always)]
    pub fn tx_c0_esc_en(&mut self) -> crate::BitWriter<'_, ESCAPE_CONF_SPEC> {
        <crate::BitWriter<'_, ESCAPE_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to decode character 0xDB when DMA receives data.\\\\ 0: Not decode\\\\ 1: Decode\\\\"]
    #[inline(always)]
    pub fn tx_db_esc_en(&mut self) -> crate::BitWriter<'_, ESCAPE_CONF_SPEC> {
        <crate::BitWriter<'_, ESCAPE_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to decode flow control character 0x11 when DMA receives data.\\\\ 0: Not decode\\\\ 1: Decode\\\\"]
    #[inline(always)]
    pub fn tx_11_esc_en(&mut self) -> crate::BitWriter<'_, ESCAPE_CONF_SPEC> {
        <crate::BitWriter<'_, ESCAPE_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to decode flow control character 0x13 when DMA receives data.\\\\ 0: Not decode\\\\ 1: Decode\\\\"]
    #[inline(always)]
    pub fn tx_13_esc_en(&mut self) -> crate::BitWriter<'_, ESCAPE_CONF_SPEC> {
        <crate::BitWriter<'_, ESCAPE_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to replace 0xC0 by special characters when DMA sends data.\\\\ 0: Not replace\\\\ 1: Replace\\\\"]
    #[inline(always)]
    pub fn rx_c0_esc_en(&mut self) -> crate::BitWriter<'_, ESCAPE_CONF_SPEC> {
        <crate::BitWriter<'_, ESCAPE_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to replace 0xDB by special characters when DMA sends data.\\\\ 0: Not replace\\\\ 1: Replace\\\\"]
    #[inline(always)]
    pub fn rx_db_esc_en(&mut self) -> crate::BitWriter<'_, ESCAPE_CONF_SPEC> {
        <crate::BitWriter<'_, ESCAPE_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to replace flow control character 0x11 by special characters when DMA sends data.\\\\ 0: Not replace\\\\ 1: Replace\\\\"]
    #[inline(always)]
    pub fn rx_11_esc_en(&mut self) -> crate::BitWriter<'_, ESCAPE_CONF_SPEC> {
        <crate::BitWriter<'_, ESCAPE_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to replace flow control character 0x13 by special characters when DMA sends data.\\\\ 0: Not replace\\\\ 1: Replace\\\\"]
    #[inline(always)]
    pub fn rx_13_esc_en(&mut self) -> crate::BitWriter<'_, ESCAPE_CONF_SPEC> {
        <crate::BitWriter<'_, ESCAPE_CONF_SPEC>>::new(self, 7)
    }
}
#[doc = "`ESCAPE_CONF` register"]
pub struct ESCAPE_CONF_SPEC;
unsafe impl crate::RegisterSpec for ESCAPE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x33;
}
