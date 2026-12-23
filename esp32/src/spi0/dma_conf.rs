#[doc = "Register `DMA_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "out eof flag generation mode . 1: when dma pop all data from fifo 0:when ahb push all data to fifo.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OUT_EOF_MODE {
    #[doc = "0: Generate out-EOF when DMA pushes all data to FIFO."]
    Push = 0,
    #[doc = "1: Generate out-EOF when DMA pops all data from FIFO."]
    Pop  = 1,
}
impl From<OUT_EOF_MODE> for bool {
    #[inline(always)]
    fn from(variant: OUT_EOF_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<OUT_EOF_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUT_EOF_MODE {
        match self.bits {
            false => OUT_EOF_MODE::Push,
            true => OUT_EOF_MODE::Pop,
        }
    }
    #[doc = "Generate out-EOF when DMA pushes all data to FIFO."]
    #[inline(always)]
    pub fn is_push(&self) -> bool {
        *self == OUT_EOF_MODE::Push
    }
    #[doc = "Generate out-EOF when DMA pops all data from FIFO."]
    #[inline(always)]
    pub fn is_pop(&self) -> bool {
        *self == OUT_EOF_MODE::Pop
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, OUT_EOF_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Generate out-EOF when DMA pushes all data to FIFO."]
    #[inline(always)]
    pub fn push(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::Push)
    }
    #[doc = "Generate out-EOF when DMA pops all data from FIFO."]
    #[inline(always)]
    pub fn pop(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::Pop)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 2 - The bit is used to reset in dma fsm and in data fifo pointer."]
    #[inline(always)]
    pub fn in_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The bit is used to reset out dma fsm and out data fifo pointer."]
    #[inline(always)]
    pub fn out_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reset spi dma ahb master fifo pointer."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reset spi dma ahb master."]
    #[inline(always)]
    pub fn ahbm_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set bit to test in link."]
    #[inline(always)]
    pub fn in_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set bit to test out link."]
    #[inline(always)]
    pub fn out_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - when the link is empty jump to next automatically."]
    #[inline(always)]
    pub fn out_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - out eof flag generation mode . 1: when dma pop all data from fifo 0:when ahb push all data to fifo."]
    #[inline(always)]
    pub fn out_eof_mode(&self) -> crate::BitReader<OUT_EOF_MODE> {
        <crate::BitReader<OUT_EOF_MODE>>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - read descriptor use burst mode when read data for memory."]
    #[inline(always)]
    pub fn outdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - read descriptor use burst mode when write data to memory."]
    #[inline(always)]
    pub fn indscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - spi dma read data from memory in burst mode."]
    #[inline(always)]
    pub fn out_data_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14 - spi dma read data stop when in continue tx/rx mode."]
    #[inline(always)]
    pub fn dma_rx_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - spi dma write data stop when in continue tx/rx mode."]
    #[inline(always)]
    pub fn dma_tx_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - spi dma continue tx/rx data."]
    #[inline(always)]
    pub fn dma_continue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - The bit is used to reset in dma fsm and in data fifo pointer."]
    #[inline(always)]
    pub fn in_rst(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The bit is used to reset out dma fsm and out data fifo pointer."]
    #[inline(always)]
    pub fn out_rst(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - reset spi dma ahb master fifo pointer."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - reset spi dma ahb master."]
    #[inline(always)]
    pub fn ahbm_rst(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set bit to test in link."]
    #[inline(always)]
    pub fn in_loop_test(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set bit to test out link."]
    #[inline(always)]
    pub fn out_loop_test(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - when the link is empty jump to next automatically."]
    #[inline(always)]
    pub fn out_auto_wrback(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - out eof flag generation mode . 1: when dma pop all data from fifo 0:when ahb push all data to fifo."]
    #[inline(always)]
    pub fn out_eof_mode(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC, OUT_EOF_MODE> {
        <crate::BitWriter<'_, DMA_CONF_SPEC, OUT_EOF_MODE>>::new(self, 9)
    }
    #[doc = "Bit 10 - read descriptor use burst mode when read data for memory."]
    #[inline(always)]
    pub fn outdscr_burst_en(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - read descriptor use burst mode when write data to memory."]
    #[inline(always)]
    pub fn indscr_burst_en(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - spi dma read data from memory in burst mode."]
    #[inline(always)]
    pub fn out_data_burst_en(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 14 - spi dma read data stop when in continue tx/rx mode."]
    #[inline(always)]
    pub fn dma_rx_stop(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - spi dma write data stop when in continue tx/rx mode."]
    #[inline(always)]
    pub fn dma_tx_stop(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - spi dma continue tx/rx data."]
    #[inline(always)]
    pub fn dma_continue(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 16)
    }
}
#[doc = "`DMA_CONF` register"]
pub struct DMA_CONF_SPEC;
unsafe impl crate::RegisterSpec for DMA_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200;
}
