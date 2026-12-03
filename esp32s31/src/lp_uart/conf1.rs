#[doc = "Register `CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF1` writer"]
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
    #[doc = "Bits 3:7 - Configures the threshold for RX FIFO being full.\\\\Measurement unit: byte."]
    #[inline(always)]
    pub fn rxfifo_full_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bits 11:15 - Configures the threshold for TX FIFO being empty.\\\\Measurement unit: byte."]
    #[inline(always)]
    pub fn txfifo_empty_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x1f) as u8)
    }
    #[doc = "Bit 16 - Configures whether or not to invert the level of LP UART CTS signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn cts_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures whether or not to invert the level of LP UART DSR signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn dsr_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Configures whether or not to invert the level of LP UART RTS signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn rts_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Configures whether or not to invert the level of LP UART DTR signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn dtr_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Configures the DTR signal used in software flow control.\\\\ 0: Data to be transmitted is not ready.\\\\ 1: Data to be transmitted is ready.\\\\"]
    #[inline(always)]
    pub fn sw_dtr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Configures clock gating.\\\\ 0: Support clock only when the application writes registers.\\\\ 1: Always force the clock on for registers.\\\\"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 3:7 - Configures the threshold for RX FIFO being full.\\\\Measurement unit: byte."]
    #[inline(always)]
    pub fn rxfifo_full_thrhd(&mut self) -> crate::FieldWriter<'_, CONF1_SPEC, 5> {
        <crate::FieldWriter<'_, CONF1_SPEC, 5>>::new(self, 3)
    }
    #[doc = "Bits 11:15 - Configures the threshold for TX FIFO being empty.\\\\Measurement unit: byte."]
    #[inline(always)]
    pub fn txfifo_empty_thrhd(&mut self) -> crate::FieldWriter<'_, CONF1_SPEC, 5> {
        <crate::FieldWriter<'_, CONF1_SPEC, 5>>::new(self, 11)
    }
    #[doc = "Bit 16 - Configures whether or not to invert the level of LP UART CTS signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn cts_inv(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to invert the level of LP UART DSR signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn dsr_inv(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Configures whether or not to invert the level of LP UART RTS signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn rts_inv(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures whether or not to invert the level of LP UART DTR signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn dtr_inv(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures the DTR signal used in software flow control.\\\\ 0: Data to be transmitted is not ready.\\\\ 1: Data to be transmitted is ready.\\\\"]
    #[inline(always)]
    pub fn sw_dtr(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures clock gating.\\\\ 0: Support clock only when the application writes registers.\\\\ 1: Always force the clock on for registers.\\\\"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 21)
    }
}
#[doc = "`CONF1` register"]
pub struct CONF1_SPEC;
unsafe impl crate::RegisterSpec for CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6060;
}
