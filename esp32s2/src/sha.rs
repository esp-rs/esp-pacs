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
    #[doc = "0x00 - Defines the algorithm of SHA accelerator"]
    #[inline(always)]
    pub const fn mode(self) -> MODE {
        unsafe { <MODE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - String content register for calculating initial Hash Value (only effective for SHA-512/t)"]
    #[inline(always)]
    pub const fn t_string(self) -> T_STRING {
        unsafe { <T_STRING>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - String length register for calculating initial Hash Value (only effective for SHA-512/t)"]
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
    #[doc = "0x18 - Indicates if SHA Accelerator is busy or not"]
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
    pub const fn int_clear(self) -> INT_CLEAR {
        unsafe { <INT_CLEAR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - DMA-SHA interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x40..0x80 - Hash value"]
    #[inline(always)]
    pub const fn h_mem(self, n: usize) -> H_MEM {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <H_MEM>::from_ptr(self.ptr.wrapping_add(64 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x80 - Hash value"]
    #[inline(always)]
    pub fn h_mem_iter(self) -> crate::ArrayIter<H_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 4, 16) }
    }
    #[doc = "0x80..0x100 - Message"]
    #[inline(always)]
    pub const fn m_mem(self, n: usize) -> M_MEM {
        #[allow(clippy::no_effect)]
        [(); 32][n];
        unsafe { <M_MEM>::from_ptr(self.ptr.wrapping_add(128 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0x100 - Message"]
    #[inline(always)]
    pub fn m_mem_iter(self) -> crate::ArrayIter<M_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 4, 32) }
    }
}
#[doc = "Defines the algorithm of SHA accelerator\n\nRead-write, reset value `0`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = "Defines the algorithm of SHA accelerator"]
pub mod mode;
#[doc = "String content register for calculating initial Hash Value (only effective for SHA-512/t)\n\nRead-write, reset value `0`. Fields: [`R`](t_string::R), [`W`](t_string::W)."]
pub type T_STRING = crate::Reg<t_string::T_STRING_SPEC>;
#[doc = "String content register for calculating initial Hash Value (only effective for SHA-512/t)"]
pub mod t_string;
#[doc = "String length register for calculating initial Hash Value (only effective for SHA-512/t)\n\nRead-write, reset value `0`. Fields: [`R`](t_length::R), [`W`](t_length::W)."]
pub type T_LENGTH = crate::Reg<t_length::T_LENGTH_SPEC>;
#[doc = "String length register for calculating initial Hash Value (only effective for SHA-512/t)"]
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
#[doc = "Indicates if SHA Accelerator is busy or not\n\nRead-only, reset value `0`. Fields: [`R`](busy::R)."]
pub type BUSY = crate::Reg<busy::BUSY_SPEC>;
#[doc = "Indicates if SHA Accelerator is busy or not"]
pub mod busy;
#[doc = "Starts the SHA accelerator for DMA-SHA operation\n\nWrite-only, reset value `0`. Fields: [`W`](dma_start::W)."]
pub type DMA_START = crate::Reg<dma_start::DMA_START_SPEC>;
#[doc = "Starts the SHA accelerator for DMA-SHA operation"]
pub mod dma_start;
#[doc = "Continues SHA operation (only effective in DMA-SHA mode)\n\nWrite-only, reset value `0`. Fields: [`W`](dma_continue::W)."]
pub type DMA_CONTINUE = crate::Reg<dma_continue::DMA_CONTINUE_SPEC>;
#[doc = "Continues SHA operation (only effective in DMA-SHA mode)"]
pub mod dma_continue;
#[doc = "DMA-SHA interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clear::W)."]
pub type INT_CLEAR = crate::Reg<int_clear::INT_CLEAR_SPEC>;
#[doc = "DMA-SHA interrupt clear register"]
pub mod int_clear;
#[doc = "DMA-SHA interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "DMA-SHA interrupt enable register"]
pub mod int_ena;
pub use crate::aes::{date, DATE};
#[doc = "Hash value\n\nRead-write, reset value `0`. Fields: [`R`](h_mem::R), [`W`](h_mem::W)."]
pub type H_MEM = crate::Reg<h_mem::H_MEM_SPEC>;
#[doc = "Hash value"]
pub mod h_mem;
#[doc = "Message\n\nRead-write, reset value `0`. Fields: [`R`](m_mem::R), [`W`](m_mem::W)."]
pub type M_MEM = crate::Reg<m_mem::M_MEM_SPEC>;
#[doc = "Message"]
pub mod m_mem;
