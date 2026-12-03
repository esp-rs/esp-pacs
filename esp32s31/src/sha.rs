#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - Configures SHA algorithm"]
    #[inline(always)]
    pub const fn mode(self) -> MODE {
        unsafe { <MODE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - SHA 512/t configuration register 0."]
    #[inline(always)]
    pub const fn t_string(self) -> T_STRING {
        unsafe { <T_STRING>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - SHA 512/t configuration register 1."]
    #[inline(always)]
    pub const fn t_length(self) -> T_LENGTH {
        unsafe { <T_LENGTH>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Block number register (only effective for DMA-SHA)"]
    #[inline(always)]
    pub const fn dma_block_num(self) -> DMA_BLOCK_NUM {
        unsafe { <DMA_BLOCK_NUM>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Starts the SHA accelerator for Typical SHA operation"]
    #[inline(always)]
    pub const fn start(self) -> START {
        unsafe { <START>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Continues SHA operation (only effective in Typical SHA mode)"]
    #[inline(always)]
    pub const fn continue_(self) -> CONTINUE {
        unsafe { <CONTINUE>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Represents if SHA Accelerator is busy or not"]
    #[inline(always)]
    pub const fn busy(self) -> BUSY {
        unsafe { <BUSY>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Starts the SHA accelerator for DMA-SHA operation"]
    #[inline(always)]
    pub const fn dma_start(self) -> DMA_START {
        unsafe { <DMA_START>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Continues SHA operation (only effective in DMA-SHA mode)"]
    #[inline(always)]
    pub const fn dma_continue(self) -> DMA_CONTINUE {
        unsafe { <DMA_CONTINUE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - DMA-SHA interrupt clear register"]
    #[inline(always)]
    pub const fn clear_irq(self) -> CLEAR_IRQ {
        unsafe { <CLEAR_IRQ>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - DMA-SHA interrupt enable register"]
    #[inline(always)]
    pub const fn irq_ena(self) -> IRQ_ENA {
        unsafe { <IRQ_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - DMA RX FIFO Reset Signal"]
    #[inline(always)]
    pub const fn dma_rx_reset(self) -> DMA_RX_RESET {
        unsafe { <DMA_RX_RESET>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - DMA TX FIFO Reset Signal"]
    #[inline(always)]
    pub const fn dma_tx_reset(self) -> DMA_TX_RESET {
        unsafe { <DMA_TX_RESET>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - SHA free state"]
    #[inline(always)]
    pub const fn free(self) -> FREE {
        unsafe { <FREE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - DMA configuration register 3."]
    #[inline(always)]
    pub const fn sha3_shake_length(self) -> SHA3_SHAKE_LENGTH {
        unsafe { <SHA3_SHAKE_LENGTH>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40..0x80 - SHA1, SHA2-256, SM3 H memory which contains intermediate hash or final hash. \\\\ SHA1, SHA2-256, SM3 : 0x00~0x20 (R/W) \\\\ SHA2-512 : 0x00~0x40 (R/W) \\\\"]
    #[inline(always)]
    pub const fn h_mem(self, n: usize) -> H_MEM {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <H_MEM>::from_ptr(self.ptr.wrapping_add(64 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x80 - SHA1, SHA2-256, SM3 H memory which contains intermediate hash or final hash. \\\\ SHA1, SHA2-256, SM3 : 0x00~0x20 (R/W) \\\\ SHA2-512 : 0x00~0x40 (R/W) \\\\"]
    #[inline(always)]
    pub fn h_mem_iter(self) -> crate::ArrayIter<H_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 4, 16) }
    }
    #[doc = "0x80..0x100 - SHA1, SHA2-256, SM3 M memory which contains message. \\\\ SHA1, SHA2-256, SM3 : 0x00~0x40 \\\\ SHA2-512 : 0x00~0x80 \\\\"]
    #[inline(always)]
    pub const fn m_mem(self, n: usize) -> M_MEM {
        #[allow(clippy::no_effect)]
        [(); 32][n];
        unsafe { <M_MEM>::from_ptr(self.ptr.wrapping_add(128 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0x100 - SHA1, SHA2-256, SM3 M memory which contains message. \\\\ SHA1, SHA2-256, SM3 : 0x00~0x40 \\\\ SHA2-512 : 0x00~0x80 \\\\"]
    #[inline(always)]
    pub fn m_mem_iter(self) -> crate::ArrayIter<M_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 4, 32) }
    }
    #[doc = "0x100..0x1c8 - SHA3, SHAKE H memory which contains intermediate hash or final hash."]
    #[inline(always)]
    pub const fn sha3_h_mem(self, n: usize) -> SHA3_H_MEM {
        #[allow(clippy::no_effect)]
        [(); 50][n];
        unsafe { <SHA3_H_MEM>::from_ptr(self.ptr.wrapping_add(256 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x1c8 - SHA3, SHAKE H memory which contains intermediate hash or final hash."]
    #[inline(always)]
    pub fn sha3_h_mem_iter(self) -> crate::ArrayIter<SHA3_H_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 4, 50) }
    }
    #[doc = "0x200..0x2c8 - SHA3, SHAKE M memory which contains message."]
    #[inline(always)]
    pub const fn sha3_m_mem(self, n: usize) -> SHA3_M_MEM {
        #[allow(clippy::no_effect)]
        [(); 50][n];
        unsafe { <SHA3_M_MEM>::from_ptr(self.ptr.wrapping_add(512 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x200..0x2c8 - SHA3, SHAKE M memory which contains message."]
    #[inline(always)]
    pub fn sha3_m_mem_iter(self) -> crate::ArrayIter<SHA3_M_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(512), 4, 50) }
    }
}
#[doc = "Configures SHA algorithm\n\nRead-write, reset value `0x02`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = "Configures SHA algorithm"]
pub mod mode;
#[doc = "SHA 512/t configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](t_string::R), [`W`](t_string::W)."]
pub type T_STRING = crate::Reg<t_string::T_STRING_SPEC>;
#[doc = "SHA 512/t configuration register 0."]
pub mod t_string;
#[doc = "SHA 512/t configuration register 1.\n\nRead-write, reset value `0`. Fields: [`R`](t_length::R), [`W`](t_length::W)."]
pub type T_LENGTH = crate::Reg<t_length::T_LENGTH_SPEC>;
#[doc = "SHA 512/t configuration register 1."]
pub mod t_length;
#[doc = "Block number register (only effective for DMA-SHA)\n\nRead-write, reset value `0`. Fields: [`R`](dma_block_num::R), [`W`](dma_block_num::W)."]
pub type DMA_BLOCK_NUM = crate::Reg<dma_block_num::DMA_BLOCK_NUM_SPEC>;
#[doc = "Block number register (only effective for DMA-SHA)"]
pub mod dma_block_num;
#[doc = "Starts the SHA accelerator for Typical SHA operation\n\nWrite-only, reset value `0`. Fields: [`W`](start::W)."]
pub type START = crate::Reg<start::START_SPEC>;
#[doc = "Starts the SHA accelerator for Typical SHA operation"]
pub mod start;
#[doc = "Continues SHA operation (only effective in Typical SHA mode)\n\nWrite-only, reset value `0`. Fields: [`W`](continue_::W)."]
pub type CONTINUE = crate::Reg<continue_::CONTINUE_SPEC>;
#[doc = "Continues SHA operation (only effective in Typical SHA mode)"]
pub mod continue_;
#[doc = "Represents if SHA Accelerator is busy or not\n\nRead-only, reset value `0`. Fields: [`R`](busy::R)."]
pub type BUSY = crate::Reg<busy::BUSY_SPEC>;
#[doc = "Represents if SHA Accelerator is busy or not"]
pub mod busy;
#[doc = "Starts the SHA accelerator for DMA-SHA operation\n\nWrite-only, reset value `0`. Fields: [`W`](dma_start::W)."]
pub type DMA_START = crate::Reg<dma_start::DMA_START_SPEC>;
#[doc = "Starts the SHA accelerator for DMA-SHA operation"]
pub mod dma_start;
#[doc = "Continues SHA operation (only effective in DMA-SHA mode)\n\nWrite-only, reset value `0`. Fields: [`W`](dma_continue::W)."]
pub type DMA_CONTINUE = crate::Reg<dma_continue::DMA_CONTINUE_SPEC>;
#[doc = "Continues SHA operation (only effective in DMA-SHA mode)"]
pub mod dma_continue;
#[doc = "DMA-SHA interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](clear_irq::W)."]
pub type CLEAR_IRQ = crate::Reg<clear_irq::CLEAR_IRQ_SPEC>;
#[doc = "DMA-SHA interrupt clear register"]
pub mod clear_irq;
#[doc = "DMA-SHA interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](irq_ena::R), [`W`](irq_ena::W)."]
pub type IRQ_ENA = crate::Reg<irq_ena::IRQ_ENA_SPEC>;
#[doc = "DMA-SHA interrupt enable register"]
pub mod irq_ena;
#[doc = "Version control register\n\nRead-write, reset value `0x2025_0623`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
#[doc = "DMA RX FIFO Reset Signal\n\nWrite-only, reset value `0`. Fields: [`W`](dma_rx_reset::W)."]
pub type DMA_RX_RESET = crate::Reg<dma_rx_reset::DMA_RX_RESET_SPEC>;
#[doc = "DMA RX FIFO Reset Signal"]
pub mod dma_rx_reset;
#[doc = "DMA TX FIFO Reset Signal\n\nWrite-only, reset value `0`. Fields: [`W`](dma_tx_reset::W)."]
pub type DMA_TX_RESET = crate::Reg<dma_tx_reset::DMA_TX_RESET_SPEC>;
#[doc = "DMA TX FIFO Reset Signal"]
pub mod dma_tx_reset;
#[doc = "SHA free state\n\nRead-write, reset value `0x01`. Fields: [`R`](free::R), [`W`](free::W)."]
pub type FREE = crate::Reg<free::FREE_SPEC>;
#[doc = "SHA free state"]
pub mod free;
#[doc = "DMA configuration register 3.\n\nRead-write, reset value `0x32`. Fields: [`R`](sha3_shake_length::R), [`W`](sha3_shake_length::W)."]
pub type SHA3_SHAKE_LENGTH = crate::Reg<sha3_shake_length::SHA3_SHAKE_LENGTH_SPEC>;
#[doc = "DMA configuration register 3."]
pub mod sha3_shake_length;
#[doc = "SHA1, SHA2-256, SM3 H memory which contains intermediate hash or final hash. \\\\ SHA1, SHA2-256, SM3 : 0x00~0x20 (R/W) \\\\ SHA2-512 : 0x00~0x40 (R/W) \\\\\n\nRead-write, reset value `0`. Fields: [`R`](h_mem::R), [`W`](h_mem::W)."]
pub type H_MEM = crate::Reg<h_mem::H_MEM_SPEC>;
#[doc = "SHA1, SHA2-256, SM3 H memory which contains intermediate hash or final hash. \\\\ SHA1, SHA2-256, SM3 : 0x00~0x20 (R/W) \\\\ SHA2-512 : 0x00~0x40 (R/W) \\\\"]
pub mod h_mem;
#[doc = "SHA1, SHA2-256, SM3 M memory which contains message. \\\\ SHA1, SHA2-256, SM3 : 0x00~0x40 \\\\ SHA2-512 : 0x00~0x80 \\\\\n\nRead-write, reset value `0`. Fields: [`R`](m_mem::R), [`W`](m_mem::W)."]
pub type M_MEM = crate::Reg<m_mem::M_MEM_SPEC>;
#[doc = "SHA1, SHA2-256, SM3 M memory which contains message. \\\\ SHA1, SHA2-256, SM3 : 0x00~0x40 \\\\ SHA2-512 : 0x00~0x80 \\\\"]
pub mod m_mem;
#[doc = "SHA3, SHAKE H memory which contains intermediate hash or final hash.\n\nRead-write, reset value `0`. Fields: [`R`](sha3_h_mem::R), [`W`](sha3_h_mem::W)."]
pub type SHA3_H_MEM = crate::Reg<sha3_h_mem::SHA3_H_MEM_SPEC>;
#[doc = "SHA3, SHAKE H memory which contains intermediate hash or final hash."]
pub mod sha3_h_mem;
#[doc = "SHA3, SHAKE M memory which contains message.\n\nRead-write, reset value `0`. Fields: [`R`](sha3_m_mem::R), [`W`](sha3_m_mem::W)."]
pub type SHA3_M_MEM = crate::Reg<sha3_m_mem::SHA3_M_MEM_SPEC>;
#[doc = "SHA3, SHAKE M memory which contains message."]
pub mod sha3_m_mem;
