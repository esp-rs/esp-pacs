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
    #[doc = "0x00 - Initial configuration register."]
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
    #[doc = "0x0c - DMA configuration register 0."]
    #[inline(always)]
    pub const fn dma_block_num(self) -> DMA_BLOCK_NUM {
        unsafe { <DMA_BLOCK_NUM>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Typical SHA configuration register 0."]
    #[inline(always)]
    pub const fn start(self) -> START {
        unsafe { <START>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Typical SHA configuration register 1."]
    #[inline(always)]
    pub const fn continue_(self) -> CONTINUE {
        unsafe { <CONTINUE>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Busy register."]
    #[inline(always)]
    pub const fn busy(self) -> BUSY {
        unsafe { <BUSY>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - DMA configuration register 1."]
    #[inline(always)]
    pub const fn dma_start(self) -> DMA_START {
        unsafe { <DMA_START>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - DMA configuration register 2."]
    #[inline(always)]
    pub const fn dma_continue(self) -> DMA_CONTINUE {
        unsafe { <DMA_CONTINUE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Interrupt clear register."]
    #[inline(always)]
    pub const fn clear_irq(self) -> CLEAR_IRQ {
        unsafe { <CLEAR_IRQ>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Interrupt enable register."]
    #[inline(always)]
    pub const fn irq_ena(self) -> IRQ_ENA {
        unsafe { <IRQ_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Date register."]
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
}
#[doc = "Initial configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = "Initial configuration register."]
pub mod mode;
#[doc = "SHA 512/t configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](t_string::R), [`W`](t_string::W)."]
pub type T_STRING = crate::Reg<t_string::T_STRING_SPEC>;
#[doc = "SHA 512/t configuration register 0."]
pub mod t_string;
#[doc = "SHA 512/t configuration register 1.\n\nRead-write, reset value `0`. Fields: [`R`](t_length::R), [`W`](t_length::W)."]
pub type T_LENGTH = crate::Reg<t_length::T_LENGTH_SPEC>;
#[doc = "SHA 512/t configuration register 1."]
pub mod t_length;
#[doc = "DMA configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](dma_block_num::R), [`W`](dma_block_num::W)."]
pub type DMA_BLOCK_NUM = crate::Reg<dma_block_num::DMA_BLOCK_NUM_SPEC>;
#[doc = "DMA configuration register 0."]
pub mod dma_block_num;
#[doc = "Typical SHA configuration register 0.\n\nWrite-only, reset value `0`. Fields: [`W`](start::W)."]
pub type START = crate::Reg<start::START_SPEC>;
#[doc = "Typical SHA configuration register 0."]
pub mod start;
#[doc = "Typical SHA configuration register 1.\n\nWrite-only, reset value `0`. Fields: [`W`](continue_::W)."]
pub type CONTINUE = crate::Reg<continue_::CONTINUE_SPEC>;
#[doc = "Typical SHA configuration register 1."]
pub mod continue_;
#[doc = "Busy register.\n\nRead-only, reset value `0`. Fields: [`R`](busy::R)."]
pub type BUSY = crate::Reg<busy::BUSY_SPEC>;
#[doc = "Busy register."]
pub mod busy;
#[doc = "DMA configuration register 1.\n\nWrite-only, reset value `0`. Fields: [`W`](dma_start::W)."]
pub type DMA_START = crate::Reg<dma_start::DMA_START_SPEC>;
#[doc = "DMA configuration register 1."]
pub mod dma_start;
#[doc = "DMA configuration register 2.\n\nWrite-only, reset value `0`. Fields: [`W`](dma_continue::W)."]
pub type DMA_CONTINUE = crate::Reg<dma_continue::DMA_CONTINUE_SPEC>;
#[doc = "DMA configuration register 2."]
pub mod dma_continue;
#[doc = "Interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](clear_irq::W)."]
pub type CLEAR_IRQ = crate::Reg<clear_irq::CLEAR_IRQ_SPEC>;
#[doc = "Interrupt clear register."]
pub mod clear_irq;
#[doc = "Interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](irq_ena::R), [`W`](irq_ena::W)."]
pub type IRQ_ENA = crate::Reg<irq_ena::IRQ_ENA_SPEC>;
#[doc = "Interrupt enable register."]
pub mod irq_ena;
pub use crate::apb_ctrl::{date, DATE};
#[doc = "Sha H memory which contains intermediate hash or finial hash.\n\nRead-write, reset value `0`. Fields: [`R`](h_mem::R), [`W`](h_mem::W)."]
pub type H_MEM = crate::Reg<h_mem::H_MEM_SPEC>;
#[doc = "Sha H memory which contains intermediate hash or finial hash."]
pub mod h_mem;
#[doc = "Sha M memory which contains message.\n\nRead-write, reset value `0`. Fields: [`R`](m_mem::R), [`W`](m_mem::W)."]
pub type M_MEM = crate::Reg<m_mem::M_MEM_SPEC>;
#[doc = "Sha M memory which contains message."]
pub mod m_mem;
