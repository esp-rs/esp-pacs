#[doc = "Register `RX_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_CTRL` writer"]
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
    #[doc = "Bit 0 - write this bit to enable the bitscrambler rx"]
    #[inline(always)]
    pub fn rx_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - write this bit to pause the bitscrambler rx core"]
    #[inline(always)]
    pub fn rx_pause(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - write this bit to halt the bitscrambler rx core"]
    #[inline(always)]
    pub fn rx_halt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Selects how RX counts trailing bits after input EOF. 0: count bits read from the peripheral buffer. 1: count bits written to the DMA FIFO."]
    #[inline(always)]
    pub fn rx_eof_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - write this bit to specify the LOOP instruction condition mode of bitscrambler rx core, 0: use the little than operator to get the condition, 1: use not equal operator to get the condition"]
    #[inline(always)]
    pub fn rx_cond_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - write this bit to set the bitscrambler rx core fetch instruction mode, 0: prefetch by reset, 1: fetch by instrutions"]
    #[inline(always)]
    pub fn rx_fetch_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - write this bit to set the bitscrambler rx core halt mode when rx_halt is set, 0: wait write data back done, , 1: ignore write data back"]
    #[inline(always)]
    pub fn rx_halt_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - write this bit to set the bitscrambler rx core read data mode when EOF received.0: wait read data, 1: ignore read data"]
    #[inline(always)]
    pub fn rx_rd_dummy(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - write this bit to enable the bitscrambler rx"]
    #[inline(always)]
    pub fn rx_ena(&mut self) -> crate::BitWriter<'_, RX_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - write this bit to pause the bitscrambler rx core"]
    #[inline(always)]
    pub fn rx_pause(&mut self) -> crate::BitWriter<'_, RX_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - write this bit to halt the bitscrambler rx core"]
    #[inline(always)]
    pub fn rx_halt(&mut self) -> crate::BitWriter<'_, RX_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Selects how RX counts trailing bits after input EOF. 0: count bits read from the peripheral buffer. 1: count bits written to the DMA FIFO."]
    #[inline(always)]
    pub fn rx_eof_mode(&mut self) -> crate::BitWriter<'_, RX_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - write this bit to specify the LOOP instruction condition mode of bitscrambler rx core, 0: use the little than operator to get the condition, 1: use not equal operator to get the condition"]
    #[inline(always)]
    pub fn rx_cond_mode(&mut self) -> crate::BitWriter<'_, RX_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - write this bit to set the bitscrambler rx core fetch instruction mode, 0: prefetch by reset, 1: fetch by instrutions"]
    #[inline(always)]
    pub fn rx_fetch_mode(&mut self) -> crate::BitWriter<'_, RX_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - write this bit to set the bitscrambler rx core halt mode when rx_halt is set, 0: wait write data back done, , 1: ignore write data back"]
    #[inline(always)]
    pub fn rx_halt_mode(&mut self) -> crate::BitWriter<'_, RX_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - write this bit to set the bitscrambler rx core read data mode when EOF received.0: wait read data, 1: ignore read data"]
    #[inline(always)]
    pub fn rx_rd_dummy(&mut self) -> crate::BitWriter<'_, RX_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - write this bit to reset the bitscrambler rx fifo"]
    #[inline(always)]
    pub fn rx_fifo_rst(&mut self) -> crate::BitWriter<'_, RX_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_SPEC>>::new(self, 8)
    }
}
#[doc = "`RX_CTRL` register"]
pub struct RX_CTRL_SPEC;
unsafe impl crate::RegisterSpec for RX_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
