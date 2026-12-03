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
    #[doc = "0x00 - Configures RMA algorithm"]
    #[inline(always)]
    pub const fn config(self) -> CONFIG {
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Starts the RMA module."]
    #[inline(always)]
    pub const fn trigger(self) -> TRIGGER {
        unsafe { <TRIGGER>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - query state in rma"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Query result in rma"]
    #[inline(always)]
    pub const fn log(self) -> LOG {
        unsafe { <LOG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - RMA interrupt raw register, valid in level."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - RMA interrupt status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - RMA interrupt enable register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - RMA interrupt clear register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - RMA result reg."]
    #[inline(always)]
    pub const fn result_st(self) -> RESULT_ST {
        unsafe { <RESULT_ST>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - RMA clr result reg."]
    #[inline(always)]
    pub const fn result_clr(self) -> RESULT_CLR {
        unsafe { <RESULT_CLR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - RMA timeout limit configurate register"]
    #[inline(always)]
    pub const fn timeout_limit(self) -> TIMEOUT_LIMIT {
        unsafe { <TIMEOUT_LIMIT>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x7c - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - RMA chip info memory."]
    #[inline(always)]
    pub const fn chip_info_source_mem(self, n: usize) -> CHIP_INFO_SOURCE_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CHIP_INFO_SOURCE_MEM>::from_ptr(self.ptr.wrapping_add(128 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80 - RMA chip info memory."]
    #[inline(always)]
    pub fn chip_info_source_mem_iter(self) -> crate::ArrayIter<CHIP_INFO_SOURCE_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 1, 4) }
    }
    #[doc = "0x84 - RMA nonce memory."]
    #[inline(always)]
    pub const fn nonce_mem(self, n: usize) -> NONCE_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <NONCE_MEM>::from_ptr(self.ptr.wrapping_add(132 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x84 - RMA nonce memory."]
    #[inline(always)]
    pub fn nonce_mem_iter(self) -> crate::ArrayIter<NONCE_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(132), 1, 4) }
    }
    #[doc = "0x88 - RMA USC memory."]
    #[inline(always)]
    pub const fn usc_mem(self, n: usize) -> USC_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <USC_MEM>::from_ptr(self.ptr.wrapping_add(136 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x88 - RMA USC memory."]
    #[inline(always)]
    pub fn usc_mem_iter(self) -> crate::ArrayIter<USC_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(136), 1, 4) }
    }
    #[doc = "0x8c - RMA public key memory ."]
    #[inline(always)]
    pub const fn public_key_mem(self, n: usize) -> PUBLIC_KEY_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <PUBLIC_KEY_MEM>::from_ptr(self.ptr.wrapping_add(140 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x8c - RMA public key memory ."]
    #[inline(always)]
    pub fn public_key_mem_iter(self) -> crate::ArrayIter<PUBLIC_KEY_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(140), 1, 4) }
    }
    #[doc = "0x90 - RMA signature r memory ."]
    #[inline(always)]
    pub const fn sign_mem(self, n: usize) -> SIGN_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SIGN_MEM>::from_ptr(self.ptr.wrapping_add(144 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x90 - RMA signature r memory ."]
    #[inline(always)]
    pub fn sign_mem_iter(self) -> crate::ArrayIter<SIGN_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(144), 1, 4) }
    }
    #[doc = "0x94 - RMA cert hash memory."]
    #[inline(always)]
    pub const fn cert_hash_mem(self, n: usize) -> CERT_HASH_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CERT_HASH_MEM>::from_ptr(self.ptr.wrapping_add(148 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x94 - RMA cert hash memory."]
    #[inline(always)]
    pub fn cert_hash_mem_iter(self) -> crate::ArrayIter<CERT_HASH_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(148), 1, 4) }
    }
    #[doc = "0x98 - RMA chip info memory ."]
    #[inline(always)]
    pub const fn chip_info_mem(self, n: usize) -> CHIP_INFO_MEM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CHIP_INFO_MEM>::from_ptr(self.ptr.wrapping_add(152 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x98 - RMA chip info memory ."]
    #[inline(always)]
    pub fn chip_info_mem_iter(self) -> crate::ArrayIter<CHIP_INFO_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(152), 1, 4) }
    }
}
#[doc = "Configures RMA algorithm\n\nRead-write, reset value `0`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = "Configures RMA algorithm"]
pub mod config;
#[doc = "Starts the RMA module.\n\nWrite-only, reset value `0`. Fields: [`W`](trigger::W)."]
pub type TRIGGER = crate::Reg<trigger::TRIGGER_SPEC>;
#[doc = "Starts the RMA module."]
pub mod trigger;
#[doc = "query state in rma\n\nRead-only, reset value `0`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "query state in rma"]
pub mod state;
#[doc = "Query result in rma\n\nRead-only, reset value `0`. Fields: [`R`](log::R)."]
pub type LOG = crate::Reg<log::LOG_SPEC>;
#[doc = "Query result in rma"]
pub mod log;
#[doc = "RMA interrupt raw register, valid in level.\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "RMA interrupt raw register, valid in level."]
pub mod int_raw;
#[doc = "RMA interrupt status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "RMA interrupt status register."]
pub mod int_st;
#[doc = "RMA interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "RMA interrupt enable register."]
pub mod int_ena;
#[doc = "RMA interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "RMA interrupt clear register."]
pub mod int_clr;
#[doc = "RMA result reg.\n\nRead-only, reset value `0`. Fields: [`R`](result_st::R)."]
pub type RESULT_ST = crate::Reg<result_st::RESULT_ST_SPEC>;
#[doc = "RMA result reg."]
pub mod result_st;
#[doc = "RMA clr result reg.\n\nWrite-only, reset value `0`. Fields: [`W`](result_clr::W)."]
pub type RESULT_CLR = crate::Reg<result_clr::RESULT_CLR_SPEC>;
#[doc = "RMA clr result reg."]
pub mod result_clr;
#[doc = "RMA timeout limit configurate register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](timeout_limit::R), [`W`](timeout_limit::W)."]
pub type TIMEOUT_LIMIT = crate::Reg<timeout_limit::TIMEOUT_LIMIT_SPEC>;
#[doc = "RMA timeout limit configurate register"]
pub mod timeout_limit;
#[doc = "Version control register\n\nRead-write, reset value `0x2025_0819`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
#[doc = "RMA chip info memory.\n\nRead-write, reset value `0`. Fields: [`R`](chip_info_source_mem::R), [`W`](chip_info_source_mem::W)."]
pub type CHIP_INFO_SOURCE_MEM = crate::Reg<chip_info_source_mem::CHIP_INFO_SOURCE_MEM_SPEC>;
#[doc = "RMA chip info memory."]
pub mod chip_info_source_mem;
#[doc = "RMA nonce memory.\n\nRead-write, reset value `0`. Fields: [`R`](nonce_mem::R), [`W`](nonce_mem::W)."]
pub type NONCE_MEM = crate::Reg<nonce_mem::NONCE_MEM_SPEC>;
#[doc = "RMA nonce memory."]
pub mod nonce_mem;
#[doc = "RMA USC memory.\n\nRead-write, reset value `0`. Fields: [`R`](usc_mem::R), [`W`](usc_mem::W)."]
pub type USC_MEM = crate::Reg<usc_mem::USC_MEM_SPEC>;
#[doc = "RMA USC memory."]
pub mod usc_mem;
#[doc = "RMA public key memory .\n\nRead-write, reset value `0`. Fields: [`R`](public_key_mem::R), [`W`](public_key_mem::W)."]
pub type PUBLIC_KEY_MEM = crate::Reg<public_key_mem::PUBLIC_KEY_MEM_SPEC>;
#[doc = "RMA public key memory ."]
pub mod public_key_mem;
#[doc = "RMA signature r memory .\n\nRead-write, reset value `0`. Fields: [`R`](sign_mem::R), [`W`](sign_mem::W)."]
pub type SIGN_MEM = crate::Reg<sign_mem::SIGN_MEM_SPEC>;
#[doc = "RMA signature r memory ."]
pub mod sign_mem;
#[doc = "RMA cert hash memory.\n\nRead-write, reset value `0`. Fields: [`R`](cert_hash_mem::R), [`W`](cert_hash_mem::W)."]
pub type CERT_HASH_MEM = crate::Reg<cert_hash_mem::CERT_HASH_MEM_SPEC>;
#[doc = "RMA cert hash memory."]
pub mod cert_hash_mem;
#[doc = "RMA chip info memory .\n\nRead-write, reset value `0`. Fields: [`R`](chip_info_mem::R), [`W`](chip_info_mem::W)."]
pub type CHIP_INFO_MEM = crate::Reg<chip_info_mem::CHIP_INFO_MEM_SPEC>;
#[doc = "RMA chip info memory ."]
pub mod chip_info_mem;
