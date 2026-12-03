#[doc = "Register `FIFO_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FIFO_CONF` writer"]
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
    #[doc = "Bits 0:4 - Configures the water mark threshold of RXFIFO in nonfifo access mode. When I2C_FIFO_PRT_EN is 1 and RX FIFO counter is bigger than I2C_RXFIFO_WM_THRHD\\[4:0\\], I2C_RXFIFO_WM_INT_RAW bit will be valid. \\tododone{For CJ, please check this description. I habe doubt about reg_reg_fifo_prt_en.CJ: modified}"]
    #[inline(always)]
    pub fn rxfifo_wm_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - Configures the water mark threshold of TXFIFO in nonfifo access mode. When I2C_FIFO_PRT_EN is 1 and TC FIFO counter is bigger than I2C_TXFIFO_WM_THRHD\\[4:0\\], I2C_TXFIFO_WM_INT_RAW bit will be valid."]
    #[inline(always)]
    pub fn txfifo_wm_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bit 10 - Configures to enable APB nonfifo access."]
    #[inline(always)]
    pub fn nonfifo_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures the slave to enable dual address mode. When this mode is enabled, the byte received after the I2C address byte represents the offset address in the I2C Slave RAM. \\\\ 0: Disable\\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn fifo_addr_cfg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures to reset RXFIFO.\\\\ 0: No effect \\\\ 1: Reset"]
    #[inline(always)]
    pub fn rx_fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures to reset TXFIFO.\\\\ 0: No effect \\\\ 1: Reset"]
    #[inline(always)]
    pub fn tx_fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Configures to enable FIFO pointer in non-fifo access mode. This bit controls the valid bits and the TX/RX FIFO overflow, underflow, full and empty interrupts.\\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn fifo_prt_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - Configures the water mark threshold of RXFIFO in nonfifo access mode. When I2C_FIFO_PRT_EN is 1 and RX FIFO counter is bigger than I2C_RXFIFO_WM_THRHD\\[4:0\\], I2C_RXFIFO_WM_INT_RAW bit will be valid. \\tododone{For CJ, please check this description. I habe doubt about reg_reg_fifo_prt_en.CJ: modified}"]
    #[inline(always)]
    pub fn rxfifo_wm_thrhd(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9 - Configures the water mark threshold of TXFIFO in nonfifo access mode. When I2C_FIFO_PRT_EN is 1 and TC FIFO counter is bigger than I2C_TXFIFO_WM_THRHD\\[4:0\\], I2C_TXFIFO_WM_INT_RAW bit will be valid."]
    #[inline(always)]
    pub fn txfifo_wm_thrhd(&mut self) -> crate::FieldWriter<'_, FIFO_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, FIFO_CONF_SPEC, 5>>::new(self, 5)
    }
    #[doc = "Bit 10 - Configures to enable APB nonfifo access."]
    #[inline(always)]
    pub fn nonfifo_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures the slave to enable dual address mode. When this mode is enabled, the byte received after the I2C address byte represents the offset address in the I2C Slave RAM. \\\\ 0: Disable\\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn fifo_addr_cfg_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures to reset RXFIFO.\\\\ 0: No effect \\\\ 1: Reset"]
    #[inline(always)]
    pub fn rx_fifo_rst(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures to reset TXFIFO.\\\\ 0: No effect \\\\ 1: Reset"]
    #[inline(always)]
    pub fn tx_fifo_rst(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures to enable FIFO pointer in non-fifo access mode. This bit controls the valid bits and the TX/RX FIFO overflow, underflow, full and empty interrupts.\\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn fifo_prt_en(&mut self) -> crate::BitWriter<'_, FIFO_CONF_SPEC> {
        <crate::BitWriter<'_, FIFO_CONF_SPEC>>::new(self, 14)
    }
}
#[doc = "`FIFO_CONF` register"]
pub struct FIFO_CONF_SPEC;
unsafe impl crate::RegisterSpec for FIFO_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x408b;
}
