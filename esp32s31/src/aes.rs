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
    #[doc = "0x00..0x20 - AES key data register %s"]
    #[inline(always)]
    pub const fn key(self, n: usize) -> KEY {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <KEY>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x20 - AES key data register %s"]
    #[inline(always)]
    pub fn key_iter(self) -> crate::ArrayIter<KEY> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 8) }
    }
    #[doc = "0x20..0x30 - Source text data register %s"]
    #[inline(always)]
    pub const fn text_in(self, n: usize) -> TEXT_IN {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TEXT_IN>::from_ptr(self.ptr.wrapping_add(32 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x20..0x30 - Source text data register %s"]
    #[inline(always)]
    pub fn text_in_iter(self) -> crate::ArrayIter<TEXT_IN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(32), 4, 4) }
    }
    #[doc = "0x30..0x40 - Result text data register %s"]
    #[inline(always)]
    pub const fn text_out(self, n: usize) -> TEXT_OUT {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TEXT_OUT>::from_ptr(self.ptr.wrapping_add(48 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x40 - Result text data register %s"]
    #[inline(always)]
    pub fn text_out_iter(self) -> crate::ArrayIter<TEXT_OUT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 4, 4) }
    }
    #[doc = "0x40 - Defines key length and encryption / decryption"]
    #[inline(always)]
    pub const fn mode(self) -> MODE {
        unsafe { <MODE>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - AES Endian configure register"]
    #[inline(always)]
    pub const fn endian(self) -> ENDIAN {
        unsafe { <ENDIAN>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Operation start controlling register"]
    #[inline(always)]
    pub const fn trigger(self) -> TRIGGER {
        unsafe { <TRIGGER>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Operation status register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50..0x60 - The memory that stores initialization vector"]
    #[inline(always)]
    pub const fn iv_mem(self, n: usize) -> IV_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <IV_MEM>::from_ptr(self.ptr.wrapping_add(80 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50..0x60 - The memory that stores initialization vector"]
    #[inline(always)]
    pub fn iv_mem_iter(self) -> crate::ArrayIter<IV_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(80), 4, 4) }
    }
    #[doc = "0x60..0x70 - The memory that stores GCM hash subkey"]
    #[inline(always)]
    pub const fn h_mem(self, n: usize) -> H_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <H_MEM>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x70 - The memory that stores GCM hash subkey"]
    #[inline(always)]
    pub fn h_mem_iter(self) -> crate::ArrayIter<H_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 4) }
    }
    #[doc = "0x70..0x80 - The memory that stores J0"]
    #[inline(always)]
    pub const fn j0_mem(self, n: usize) -> J0_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <J0_MEM>::from_ptr(self.ptr.wrapping_add(112 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x70..0x80 - The memory that stores J0"]
    #[inline(always)]
    pub fn j0_mem_iter(self) -> crate::ArrayIter<J0_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(112), 4, 4) }
    }
    #[doc = "0x80..0x90 - The memory that stores T0"]
    #[inline(always)]
    pub const fn t0_mem(self, n: usize) -> T0_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <T0_MEM>::from_ptr(self.ptr.wrapping_add(128 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0x90 - The memory that stores T0"]
    #[inline(always)]
    pub fn t0_mem_iter(self) -> crate::ArrayIter<T0_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 4, 4) }
    }
    #[doc = "0x90 - Selects the working mode of the AES accelerator"]
    #[inline(always)]
    pub const fn dma_enable(self) -> DMA_ENABLE {
        unsafe { <DMA_ENABLE>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Defines the block cipher mode"]
    #[inline(always)]
    pub const fn block_mode(self) -> BLOCK_MODE {
        unsafe { <BLOCK_MODE>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Block number configuration register"]
    #[inline(always)]
    pub const fn block_num(self) -> BLOCK_NUM {
        unsafe { <BLOCK_NUM>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Standard incrementing function register"]
    #[inline(always)]
    pub const fn inc_sel(self) -> INC_SEL {
        unsafe { <INC_SEL>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Additional Authential Data block number register"]
    #[inline(always)]
    pub const fn aad_block_num(self) -> AAD_BLOCK_NUM {
        unsafe { <AAD_BLOCK_NUM>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - AES remainder bit number register"]
    #[inline(always)]
    pub const fn remainder_bit_num(self) -> REMAINDER_BIT_NUM {
        unsafe { <REMAINDER_BIT_NUM>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - AES continue register"]
    #[inline(always)]
    pub const fn continue_(self) -> CONTINUE {
        unsafe { <CONTINUE>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - DMA-AES interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - DMA-AES interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - AES version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - Operation exit controlling register"]
    #[inline(always)]
    pub const fn dma_exit(self) -> DMA_EXIT {
        unsafe { <DMA_EXIT>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xc0 - AES-DMA reset rx-fifo register"]
    #[inline(always)]
    pub const fn rx_reset(self) -> RX_RESET {
        unsafe { <RX_RESET>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - AES-DMA reset tx-fifo register"]
    #[inline(always)]
    pub const fn tx_reset(self) -> TX_RESET {
        unsafe { <TX_RESET>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xd0 - AES PSEUDO function configure register"]
    #[inline(always)]
    pub const fn pseudo(self) -> PSEUDO {
        unsafe { <PSEUDO>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - AES free state register"]
    #[inline(always)]
    pub const fn free(self) -> FREE {
        unsafe { <FREE>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
}
#[doc = "AES key data register %s\n\nRead-write, reset value `0`. Fields: [`R`](key::R), [`W`](key::W)."]
pub type KEY = crate::Reg<key::KEY_SPEC>;
#[doc = "AES key data register %s"]
pub mod key;
#[doc = "Source text data register %s\n\nRead-write, reset value `0`. Fields: [`R`](text_in::R), [`W`](text_in::W)."]
pub type TEXT_IN = crate::Reg<text_in::TEXT_IN_SPEC>;
#[doc = "Source text data register %s"]
pub mod text_in;
#[doc = "Result text data register %s\n\nRead-write, reset value `0`. Fields: [`R`](text_out::R), [`W`](text_out::W)."]
pub type TEXT_OUT = crate::Reg<text_out::TEXT_OUT_SPEC>;
#[doc = "Result text data register %s"]
pub mod text_out;
#[doc = "Defines key length and encryption / decryption\n\nRead-write, reset value `0`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = "Defines key length and encryption / decryption"]
pub mod mode;
#[doc = "AES Endian configure register\n\nRead-write, reset value `0`. Fields: [`R`](endian::R), [`W`](endian::W)."]
pub type ENDIAN = crate::Reg<endian::ENDIAN_SPEC>;
#[doc = "AES Endian configure register"]
pub mod endian;
#[doc = "Operation start controlling register\n\nWrite-only, reset value `0`. Fields: [`W`](trigger::W)."]
pub type TRIGGER = crate::Reg<trigger::TRIGGER_SPEC>;
#[doc = "Operation start controlling register"]
pub mod trigger;
#[doc = "Operation status register\n\nRead-only, reset value `0`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "Operation status register"]
pub mod state;
#[doc = "The memory that stores initialization vector\n\nRead-write, reset value `0`. Fields: [`R`](iv_mem::R), [`W`](iv_mem::W)."]
pub type IV_MEM = crate::Reg<iv_mem::IV_MEM_SPEC>;
#[doc = "The memory that stores initialization vector"]
pub mod iv_mem;
#[doc = "The memory that stores GCM hash subkey\n\nRead-write, reset value `0`. Fields: [`R`](h_mem::R), [`W`](h_mem::W)."]
pub type H_MEM = crate::Reg<h_mem::H_MEM_SPEC>;
#[doc = "The memory that stores GCM hash subkey"]
pub mod h_mem;
#[doc = "The memory that stores J0\n\nRead-write, reset value `0`. Fields: [`R`](j0_mem::R), [`W`](j0_mem::W)."]
pub type J0_MEM = crate::Reg<j0_mem::J0_MEM_SPEC>;
#[doc = "The memory that stores J0"]
pub mod j0_mem;
#[doc = "The memory that stores T0\n\nRead-write, reset value `0`. Fields: [`R`](t0_mem::R), [`W`](t0_mem::W)."]
pub type T0_MEM = crate::Reg<t0_mem::T0_MEM_SPEC>;
#[doc = "The memory that stores T0"]
pub mod t0_mem;
#[doc = "Selects the working mode of the AES accelerator\n\nRead-write, reset value `0`. Fields: [`R`](dma_enable::R), [`W`](dma_enable::W)."]
pub type DMA_ENABLE = crate::Reg<dma_enable::DMA_ENABLE_SPEC>;
#[doc = "Selects the working mode of the AES accelerator"]
pub mod dma_enable;
#[doc = "Defines the block cipher mode\n\nRead-write, reset value `0`. Fields: [`R`](block_mode::R), [`W`](block_mode::W)."]
pub type BLOCK_MODE = crate::Reg<block_mode::BLOCK_MODE_SPEC>;
#[doc = "Defines the block cipher mode"]
pub mod block_mode;
#[doc = "Block number configuration register\n\nRead-write, reset value `0`. Fields: [`R`](block_num::R), [`W`](block_num::W)."]
pub type BLOCK_NUM = crate::Reg<block_num::BLOCK_NUM_SPEC>;
#[doc = "Block number configuration register"]
pub mod block_num;
#[doc = "Standard incrementing function register\n\nRead-write, reset value `0`. Fields: [`R`](inc_sel::R), [`W`](inc_sel::W)."]
pub type INC_SEL = crate::Reg<inc_sel::INC_SEL_SPEC>;
#[doc = "Standard incrementing function register"]
pub mod inc_sel;
#[doc = "Additional Authential Data block number register\n\nRead-write, reset value `0`. Fields: [`R`](aad_block_num::R), [`W`](aad_block_num::W)."]
pub type AAD_BLOCK_NUM = crate::Reg<aad_block_num::AAD_BLOCK_NUM_SPEC>;
#[doc = "Additional Authential Data block number register"]
pub mod aad_block_num;
#[doc = "AES remainder bit number register\n\nRead-write, reset value `0`. Fields: [`R`](remainder_bit_num::R), [`W`](remainder_bit_num::W)."]
pub type REMAINDER_BIT_NUM = crate::Reg<remainder_bit_num::REMAINDER_BIT_NUM_SPEC>;
#[doc = "AES remainder bit number register"]
pub mod remainder_bit_num;
#[doc = "AES continue register\n\nWrite-only, reset value `0`. Fields: [`W`](continue_::W)."]
pub type CONTINUE = crate::Reg<continue_::CONTINUE_SPEC>;
#[doc = "AES continue register"]
pub mod continue_;
#[doc = "DMA-AES interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "DMA-AES interrupt clear register"]
pub mod int_clr;
#[doc = "DMA-AES interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "DMA-AES interrupt enable register"]
pub mod int_ena;
#[doc = "AES version control register\n\nRead-write, reset value `0x0250_7280`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "AES version control register"]
pub mod date;
#[doc = "Operation exit controlling register\n\nWrite-only, reset value `0`. Fields: [`W`](dma_exit::W)."]
pub type DMA_EXIT = crate::Reg<dma_exit::DMA_EXIT_SPEC>;
#[doc = "Operation exit controlling register"]
pub mod dma_exit;
#[doc = "AES-DMA reset rx-fifo register\n\nWrite-only, reset value `0`. Fields: [`W`](rx_reset::W)."]
pub type RX_RESET = crate::Reg<rx_reset::RX_RESET_SPEC>;
#[doc = "AES-DMA reset rx-fifo register"]
pub mod rx_reset;
#[doc = "AES-DMA reset tx-fifo register\n\nWrite-only, reset value `0`. Fields: [`W`](tx_reset::W)."]
pub type TX_RESET = crate::Reg<tx_reset::TX_RESET_SPEC>;
#[doc = "AES-DMA reset tx-fifo register"]
pub mod tx_reset;
#[doc = "AES PSEUDO function configure register\n\nRead-write, reset value `0x03c4`. Fields: [`R`](pseudo::R), [`W`](pseudo::W)."]
pub type PSEUDO = crate::Reg<pseudo::PSEUDO_SPEC>;
#[doc = "AES PSEUDO function configure register"]
pub mod pseudo;
#[doc = "AES free state register\n\nRead-write, reset value `0x01`. Fields: [`R`](free::R), [`W`](free::W)."]
pub type FREE = crate::Reg<free::FREE_SPEC>;
#[doc = "AES free state register"]
pub mod free;
