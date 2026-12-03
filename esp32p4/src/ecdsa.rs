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
    #[doc = "0x04 - ECDSA configure register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - ECDSA clock gate register"]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - ECDSA interrupt raw register, valid in level."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - ECDSA interrupt status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - ECDSA interrupt enable register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - ECDSA interrupt clear register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - ECDSA start register"]
    #[inline(always)]
    pub const fn start(self) -> START {
        unsafe { <START>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - ECDSA status register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - ECDSA result register"]
    #[inline(always)]
    pub const fn result(self) -> RESULT {
        unsafe { <RESULT>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x200 - ECDSA control SHA register"]
    #[inline(always)]
    pub const fn sha_mode(self) -> SHA_MODE {
        unsafe { <SHA_MODE>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x210 - ECDSA control SHA register"]
    #[inline(always)]
    pub const fn sha_start(self) -> SHA_START {
        unsafe { <SHA_START>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - ECDSA control SHA register"]
    #[inline(always)]
    pub const fn sha_continue(self) -> SHA_CONTINUE {
        unsafe { <SHA_CONTINUE>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - ECDSA status register"]
    #[inline(always)]
    pub const fn sha_busy(self) -> SHA_BUSY {
        unsafe { <SHA_BUSY>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x280..0x2a0 - The memory that stores message."]
    #[inline(always)]
    pub const fn message_mem(self, n: usize) -> MESSAGE_MEM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <MESSAGE_MEM>::from_ptr(self.ptr.wrapping_add(640 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x280..0x2a0 - The memory that stores message."]
    #[inline(always)]
    pub fn message_mem_iter(self) -> crate::ArrayIter<MESSAGE_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(640), 4, 8) }
    }
    #[doc = "0x3e0..0x400 - The memory that stores r."]
    #[inline(always)]
    pub const fn r_mem(self, n: usize) -> R_MEM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <R_MEM>::from_ptr(self.ptr.wrapping_add(992 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3e0..0x400 - The memory that stores r."]
    #[inline(always)]
    pub fn r_mem_iter(self) -> crate::ArrayIter<R_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(992), 4, 8) }
    }
    #[doc = "0x410..0x430 - The memory that stores s."]
    #[inline(always)]
    pub const fn s_mem(self, n: usize) -> S_MEM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <S_MEM>::from_ptr(self.ptr.wrapping_add(1040 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x410..0x430 - The memory that stores s."]
    #[inline(always)]
    pub fn s_mem_iter(self) -> crate::ArrayIter<S_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1040), 4, 8) }
    }
    #[doc = "0x440..0x460 - The memory that stores software written z."]
    #[inline(always)]
    pub const fn z_mem(self, n: usize) -> Z_MEM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <Z_MEM>::from_ptr(self.ptr.wrapping_add(1088 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x440..0x460 - The memory that stores software written z."]
    #[inline(always)]
    pub fn z_mem_iter(self) -> crate::ArrayIter<Z_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1088), 4, 8) }
    }
    #[doc = "0x470..0x490 - The memory that stores x coordinates of QA or software written k."]
    #[inline(always)]
    pub const fn qax_mem(self, n: usize) -> QAX_MEM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <QAX_MEM>::from_ptr(self.ptr.wrapping_add(1136 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x470..0x490 - The memory that stores x coordinates of QA or software written k."]
    #[inline(always)]
    pub fn qax_mem_iter(self) -> crate::ArrayIter<QAX_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1136), 4, 8) }
    }
    #[doc = "0x4a0..0x4c0 - The memory that stores y coordinates of QA."]
    #[inline(always)]
    pub const fn qay_mem(self, n: usize) -> QAY_MEM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <QAY_MEM>::from_ptr(self.ptr.wrapping_add(1184 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4a0..0x4c0 - The memory that stores y coordinates of QA."]
    #[inline(always)]
    pub fn qay_mem_iter(self) -> crate::ArrayIter<QAY_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1184), 4, 8) }
    }
}
#[doc = "ECDSA configure register\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "ECDSA configure register"]
pub mod conf;
#[doc = "ECDSA clock gate register\n\nRead-write, reset value `0`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "ECDSA clock gate register"]
pub mod clk;
#[doc = "ECDSA interrupt raw register, valid in level.\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "ECDSA interrupt raw register, valid in level."]
pub mod int_raw;
#[doc = "ECDSA interrupt status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "ECDSA interrupt status register."]
pub mod int_st;
#[doc = "ECDSA interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "ECDSA interrupt enable register."]
pub mod int_ena;
#[doc = "ECDSA interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "ECDSA interrupt clear register."]
pub mod int_clr;
#[doc = "ECDSA start register\n\nWrite-only, reset value `0`. Fields: [`W`](start::W)."]
pub type START = crate::Reg<start::START_SPEC>;
#[doc = "ECDSA start register"]
pub mod start;
#[doc = "ECDSA status register\n\nRead-only, reset value `0`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "ECDSA status register"]
pub mod state;
#[doc = "ECDSA result register\n\nRead-only, reset value `0`. Fields: [`R`](result::R)."]
pub type RESULT = crate::Reg<result::RESULT_SPEC>;
#[doc = "ECDSA result register"]
pub mod result;
#[doc = "Version control register\n\nRead-write, reset value `0x0240_9180`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
#[doc = "ECDSA control SHA register\n\nRead-write, reset value `0`. Fields: [`R`](sha_mode::R), [`W`](sha_mode::W)."]
pub type SHA_MODE = crate::Reg<sha_mode::SHA_MODE_SPEC>;
#[doc = "ECDSA control SHA register"]
pub mod sha_mode;
#[doc = "ECDSA control SHA register\n\nWrite-only, reset value `0`. Fields: [`W`](sha_start::W)."]
pub type SHA_START = crate::Reg<sha_start::SHA_START_SPEC>;
#[doc = "ECDSA control SHA register"]
pub mod sha_start;
#[doc = "ECDSA control SHA register\n\nWrite-only, reset value `0`. Fields: [`W`](sha_continue::W)."]
pub type SHA_CONTINUE = crate::Reg<sha_continue::SHA_CONTINUE_SPEC>;
#[doc = "ECDSA control SHA register"]
pub mod sha_continue;
#[doc = "ECDSA status register\n\nRead-only, reset value `0`. Fields: [`R`](sha_busy::R)."]
pub type SHA_BUSY = crate::Reg<sha_busy::SHA_BUSY_SPEC>;
#[doc = "ECDSA status register"]
pub mod sha_busy;
#[doc = "The memory that stores message.\n\nRead-write, reset value `0`. Fields: [`R`](message_mem::R), [`W`](message_mem::W)."]
pub type MESSAGE_MEM = crate::Reg<message_mem::MESSAGE_MEM_SPEC>;
#[doc = "The memory that stores message."]
pub mod message_mem;
#[doc = "The memory that stores r.\n\nRead-write, reset value `0`. Fields: [`R`](r_mem::R), [`W`](r_mem::W)."]
pub type R_MEM = crate::Reg<r_mem::R_MEM_SPEC>;
#[doc = "The memory that stores r."]
pub mod r_mem;
#[doc = "The memory that stores s.\n\nRead-write, reset value `0`. Fields: [`R`](s_mem::R), [`W`](s_mem::W)."]
pub type S_MEM = crate::Reg<s_mem::S_MEM_SPEC>;
#[doc = "The memory that stores s."]
pub mod s_mem;
#[doc = "The memory that stores software written z.\n\nRead-write, reset value `0`. Fields: [`R`](z_mem::R), [`W`](z_mem::W)."]
pub type Z_MEM = crate::Reg<z_mem::Z_MEM_SPEC>;
#[doc = "The memory that stores software written z."]
pub mod z_mem;
#[doc = "The memory that stores x coordinates of QA or software written k.\n\nRead-write, reset value `0`. Fields: [`R`](qax_mem::R), [`W`](qax_mem::W)."]
pub type QAX_MEM = crate::Reg<qax_mem::QAX_MEM_SPEC>;
#[doc = "The memory that stores x coordinates of QA or software written k."]
pub mod qax_mem;
#[doc = "The memory that stores y coordinates of QA.\n\nRead-write, reset value `0`. Fields: [`R`](qay_mem::R), [`W`](qay_mem::W)."]
pub type QAY_MEM = crate::Reg<qay_mem::QAY_MEM_SPEC>;
#[doc = "The memory that stores y coordinates of QA."]
pub mod qay_mem;
