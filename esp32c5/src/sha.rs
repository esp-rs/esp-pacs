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
    #[doc = "0x40..0x60 - Sha H memory which contains intermediate hash or finial hash."]
    #[inline(always)]
    pub const fn h_mem(self, n: usize) -> H_MEM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <H_MEM>::from_ptr(self.ptr.wrapping_add(64 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x60 - Sha H memory which contains intermediate hash or finial hash."]
    #[inline(always)]
    pub fn h_mem_iter(self) -> crate::ArrayIter<H_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 4, 8) }
    }
    #[doc = "0x80..0xc0 - Sha M memory which contains message."]
    #[inline(always)]
    pub const fn m_mem(self, n: usize) -> M_MEM {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <M_MEM>::from_ptr(self.ptr.wrapping_add(128 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0xc0 - Sha M memory which contains message."]
    #[inline(always)]
    pub fn m_mem_iter(self) -> crate::ArrayIter<M_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 4, 16) }
    }
    #[doc = "0x800 - Initial configuration register 0."]
    #[inline(always)]
    pub const fn _3_mode(self) -> _3_MODE {
        unsafe { <_3_MODE>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - Initial configuration register 1."]
    #[inline(always)]
    pub const fn _3_clean_m(self) -> _3_CLEAN_M {
        unsafe { <_3_CLEAN_M>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x80c - DMA configuration register 0."]
    #[inline(always)]
    pub const fn _3_dma_block_num(self) -> _3_DMA_BLOCK_NUM {
        unsafe { <_3_DMA_BLOCK_NUM>::from_ptr(self.ptr.wrapping_add(2060).cast()) }
    }
    #[doc = "0x810 - Typical SHA3 configuration register 0."]
    #[inline(always)]
    pub const fn _3_start(self) -> _3_START {
        unsafe { <_3_START>::from_ptr(self.ptr.wrapping_add(2064).cast()) }
    }
    #[doc = "0x814 - Typical SHA3 configuration register 1."]
    #[inline(always)]
    pub const fn _3_continue(self) -> _3_CONTINUE {
        unsafe { <_3_CONTINUE>::from_ptr(self.ptr.wrapping_add(2068).cast()) }
    }
    #[doc = "0x818 - Busy register."]
    #[inline(always)]
    pub const fn _3_busy(self) -> _3_BUSY {
        unsafe { <_3_BUSY>::from_ptr(self.ptr.wrapping_add(2072).cast()) }
    }
    #[doc = "0x81c - DMA configuration register 1."]
    #[inline(always)]
    pub const fn _3_dma_start(self) -> _3_DMA_START {
        unsafe { <_3_DMA_START>::from_ptr(self.ptr.wrapping_add(2076).cast()) }
    }
    #[doc = "0x820 - DMA configuration register 2."]
    #[inline(always)]
    pub const fn _3_dma_continue(self) -> _3_DMA_CONTINUE {
        unsafe { <_3_DMA_CONTINUE>::from_ptr(self.ptr.wrapping_add(2080).cast()) }
    }
    #[doc = "0x824 - Interrupt clear register."]
    #[inline(always)]
    pub const fn _3_clear_int(self) -> _3_CLEAR_INT {
        unsafe { <_3_CLEAR_INT>::from_ptr(self.ptr.wrapping_add(2084).cast()) }
    }
    #[doc = "0x828 - Interrupt enable register."]
    #[inline(always)]
    pub const fn _3_int_ena(self) -> _3_INT_ENA {
        unsafe { <_3_INT_ENA>::from_ptr(self.ptr.wrapping_add(2088).cast()) }
    }
    #[doc = "0x82c - DMA configuration register 3."]
    #[inline(always)]
    pub const fn _3_shake_length(self) -> _3_SHAKE_LENGTH {
        unsafe { <_3_SHAKE_LENGTH>::from_ptr(self.ptr.wrapping_add(2092).cast()) }
    }
    #[doc = "0x900..0x9c8 - Sha3 hash reg which contains intermediate hash or finial hash."]
    #[inline(always)]
    pub const fn _3_m_out_mem(self, n: usize) -> _3_M_OUT_MEM {
        #[allow(clippy::no_effect)]
        [(); 200][n];
        unsafe { <_3_M_OUT_MEM>::from_ptr(self.ptr.wrapping_add(2304 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x900..0x9c8 - Sha3 hash reg which contains intermediate hash or finial hash."]
    #[inline(always)]
    pub fn _3_m_out_mem_iter(self) -> crate::ArrayIter<_3_M_OUT_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2304), 1, 200) }
    }
    #[doc = "0xa00..0xac8 - Sha3 message reg which contains message."]
    #[inline(always)]
    pub const fn _3_m_mem(self, n: usize) -> _3_M_MEM {
        #[allow(clippy::no_effect)]
        [(); 200][n];
        unsafe { <_3_M_MEM>::from_ptr(self.ptr.wrapping_add(2560 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa00..0xac8 - Sha3 message reg which contains message."]
    #[inline(always)]
    pub fn _3_m_mem_iter(self) -> crate::ArrayIter<_3_M_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2560), 1, 200) }
    }
}
#[doc = "Configures SHA algorithm\n\nRead-write, reset value `0`. Fields: [`R`](mode::R), [`W`](mode::W)."]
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
pub use crate::aes::{date, DATE};
#[doc = "Sha H memory which contains intermediate hash or finial hash.\n\nRead-write, reset value `0`. Fields: [`R`](h_mem::R), [`W`](h_mem::W)."]
pub type H_MEM = crate::Reg<h_mem::H_MEM_SPEC>;
#[doc = "Sha H memory which contains intermediate hash or finial hash."]
pub mod h_mem;
#[doc = "Sha M memory which contains message.\n\nRead-write, reset value `0`. Fields: [`R`](m_mem::R), [`W`](m_mem::W)."]
pub type M_MEM = crate::Reg<m_mem::M_MEM_SPEC>;
#[doc = "Sha M memory which contains message."]
pub mod m_mem;
#[doc = "Initial configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](_3_mode::R), [`W`](_3_mode::W)."]
pub type _3_MODE = crate::Reg<_3_mode::_3_MODE_SPEC>;
#[doc = "Initial configuration register 0."]
pub mod _3_mode;
#[doc = "Initial configuration register 1.\n\nWrite-only, reset value `0`. Fields: [`W`](_3_clean_m::W)."]
pub type _3_CLEAN_M = crate::Reg<_3_clean_m::_3_CLEAN_M_SPEC>;
#[doc = "Initial configuration register 1."]
pub mod _3_clean_m;
#[doc = "DMA configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](_3_dma_block_num::R), [`W`](_3_dma_block_num::W)."]
pub type _3_DMA_BLOCK_NUM = crate::Reg<_3_dma_block_num::_3_DMA_BLOCK_NUM_SPEC>;
#[doc = "DMA configuration register 0."]
pub mod _3_dma_block_num;
#[doc = "Typical SHA3 configuration register 0.\n\nWrite-only, reset value `0`. Fields: [`W`](_3_start::W)."]
pub type _3_START = crate::Reg<_3_start::_3_START_SPEC>;
#[doc = "Typical SHA3 configuration register 0."]
pub mod _3_start;
#[doc = "Typical SHA3 configuration register 1.\n\nWrite-only, reset value `0`. Fields: [`W`](_3_continue::W)."]
pub type _3_CONTINUE = crate::Reg<_3_continue::_3_CONTINUE_SPEC>;
#[doc = "Typical SHA3 configuration register 1."]
pub mod _3_continue;
#[doc = "Busy register.\n\nRead-only, reset value `0`. Fields: [`R`](_3_busy::R)."]
pub type _3_BUSY = crate::Reg<_3_busy::_3_BUSY_SPEC>;
#[doc = "Busy register."]
pub mod _3_busy;
#[doc = "DMA configuration register 1.\n\nWrite-only, reset value `0`. Fields: [`W`](_3_dma_start::W)."]
pub type _3_DMA_START = crate::Reg<_3_dma_start::_3_DMA_START_SPEC>;
#[doc = "DMA configuration register 1."]
pub mod _3_dma_start;
#[doc = "DMA configuration register 2.\n\nWrite-only, reset value `0`. Fields: [`W`](_3_dma_continue::W)."]
pub type _3_DMA_CONTINUE = crate::Reg<_3_dma_continue::_3_DMA_CONTINUE_SPEC>;
#[doc = "DMA configuration register 2."]
pub mod _3_dma_continue;
#[doc = "Interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](_3_clear_int::W)."]
pub type _3_CLEAR_INT = crate::Reg<_3_clear_int::_3_CLEAR_INT_SPEC>;
#[doc = "Interrupt clear register."]
pub mod _3_clear_int;
#[doc = "Interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](_3_int_ena::R), [`W`](_3_int_ena::W)."]
pub type _3_INT_ENA = crate::Reg<_3_int_ena::_3_INT_ENA_SPEC>;
#[doc = "Interrupt enable register."]
pub mod _3_int_ena;
#[doc = "DMA configuration register 3.\n\nWrite-only, reset value `0x32`. Fields: [`W`](_3_shake_length::W)."]
pub type _3_SHAKE_LENGTH = crate::Reg<_3_shake_length::_3_SHAKE_LENGTH_SPEC>;
#[doc = "DMA configuration register 3."]
pub mod _3_shake_length;
#[doc = "Sha3 hash reg which contains intermediate hash or finial hash.\n\nRead-write, reset value `0`. Fields: [`R`](_3_m_out_mem::R), [`W`](_3_m_out_mem::W)."]
pub type _3_M_OUT_MEM = crate::Reg<_3_m_out_mem::_3_M_OUT_MEM_SPEC>;
#[doc = "Sha3 hash reg which contains intermediate hash or finial hash."]
pub mod _3_m_out_mem;
#[doc = "Sha3 message reg which contains message.\n\nRead-write, reset value `0`. Fields: [`R`](_3_m_mem::R), [`W`](_3_m_mem::W)."]
pub type _3_M_MEM = crate::Reg<_3_m_mem::_3_M_MEM_SPEC>;
#[doc = "Sha3 message reg which contains message."]
pub mod _3_m_mem;
