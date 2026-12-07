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
    #[doc = "0x28 - ECDSA timeout limit configurate register"]
    #[inline(always)]
    pub const fn timeout_limit(self) -> TIMEOUT_LIMIT {
        unsafe { <TIMEOUT_LIMIT>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - ECDSA free state"]
    #[inline(always)]
    pub const fn free(self) -> FREE {
        unsafe { <FREE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x40 - ECDSA key data register 0"]
    #[inline(always)]
    pub const fn key_0(self) -> KEY_0 {
        unsafe { <KEY_0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - ECDSA key data register 1"]
    #[inline(always)]
    pub const fn key_1(self) -> KEY_1 {
        unsafe { <KEY_1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - ECDSA key data register 2"]
    #[inline(always)]
    pub const fn key_2(self) -> KEY_2 {
        unsafe { <KEY_2>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - ECDSA key data register 3"]
    #[inline(always)]
    pub const fn key_3(self) -> KEY_3 {
        unsafe { <KEY_3>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - ECDSA key data register 4"]
    #[inline(always)]
    pub const fn key_4(self) -> KEY_4 {
        unsafe { <KEY_4>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - ECDSA key data register 5"]
    #[inline(always)]
    pub const fn key_5(self) -> KEY_5 {
        unsafe { <KEY_5>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - ECDSA key data register 6"]
    #[inline(always)]
    pub const fn key_6(self) -> KEY_6 {
        unsafe { <KEY_6>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - ECDSA key data register 7"]
    #[inline(always)]
    pub const fn key_7(self) -> KEY_7 {
        unsafe { <KEY_7>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - ECDSA key data register 8"]
    #[inline(always)]
    pub const fn key_8(self) -> KEY_8 {
        unsafe { <KEY_8>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - ECDSA key data register 9"]
    #[inline(always)]
    pub const fn key_9(self) -> KEY_9 {
        unsafe { <KEY_9>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - ECDSA key data register 10"]
    #[inline(always)]
    pub const fn key_10(self) -> KEY_10 {
        unsafe { <KEY_10>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - ECDSA key data register 11"]
    #[inline(always)]
    pub const fn key_11(self) -> KEY_11 {
        unsafe { <KEY_11>::from_ptr(self.ptr.wrapping_add(108).cast()) }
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
    #[doc = "0x280..0x2c0 - The memory that stores message."]
    #[inline(always)]
    pub const fn message_mem(self, n: usize) -> MESSAGE_MEM {
        #[allow(clippy::no_effect)]
        [(); 64][n];
        unsafe { <MESSAGE_MEM>::from_ptr(self.ptr.wrapping_add(640 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x280..0x2c0 - The memory that stores message."]
    #[inline(always)]
    pub fn message_mem_iter(self) -> crate::ArrayIter<MESSAGE_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(640), 1, 64) }
    }
    #[doc = "0x3e0..0x410 - The memory that stores r."]
    #[inline(always)]
    pub const fn r_mem(self, n: usize) -> R_MEM {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <R_MEM>::from_ptr(self.ptr.wrapping_add(992 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3e0..0x410 - The memory that stores r."]
    #[inline(always)]
    pub fn r_mem_iter(self) -> crate::ArrayIter<R_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(992), 1, 48) }
    }
    #[doc = "0x410..0x440 - The memory that stores s."]
    #[inline(always)]
    pub const fn s_mem(self, n: usize) -> S_MEM {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <S_MEM>::from_ptr(self.ptr.wrapping_add(1040 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x410..0x440 - The memory that stores s."]
    #[inline(always)]
    pub fn s_mem_iter(self) -> crate::ArrayIter<S_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1040), 1, 48) }
    }
    #[doc = "0x440..0x470 - The memory that stores software written z."]
    #[inline(always)]
    pub const fn z_mem(self, n: usize) -> Z_MEM {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <Z_MEM>::from_ptr(self.ptr.wrapping_add(1088 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x440..0x470 - The memory that stores software written z."]
    #[inline(always)]
    pub fn z_mem_iter(self) -> crate::ArrayIter<Z_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1088), 1, 48) }
    }
    #[doc = "0x470..0x4a0 - The memory that stores x coordinates of QA or software written k."]
    #[inline(always)]
    pub const fn qax_mem(self, n: usize) -> QAX_MEM {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <QAX_MEM>::from_ptr(self.ptr.wrapping_add(1136 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x470..0x4a0 - The memory that stores x coordinates of QA or software written k."]
    #[inline(always)]
    pub fn qax_mem_iter(self) -> crate::ArrayIter<QAX_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1136), 1, 48) }
    }
    #[doc = "0x4a0..0x4d0 - The memory that stores y coordinates of QA."]
    #[inline(always)]
    pub const fn qay_mem(self, n: usize) -> QAY_MEM {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <QAY_MEM>::from_ptr(self.ptr.wrapping_add(1184 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4a0..0x4d0 - The memory that stores y coordinates of QA."]
    #[inline(always)]
    pub fn qay_mem_iter(self) -> crate::ArrayIter<QAY_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1184), 1, 48) }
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
#[doc = "ECDSA timeout limit configurate register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](timeout_limit::R), [`W`](timeout_limit::W)."]
pub type TIMEOUT_LIMIT = crate::Reg<timeout_limit::TIMEOUT_LIMIT_SPEC>;
#[doc = "ECDSA timeout limit configurate register"]
pub mod timeout_limit;
#[doc = "ECDSA free state\n\nRead-write, reset value `0x01`. Fields: [`R`](free::R), [`W`](free::W)."]
pub type FREE = crate::Reg<free::FREE_SPEC>;
#[doc = "ECDSA free state"]
pub mod free;
#[doc = "ECDSA key data register 0\n\nRead-write, reset value `0`. Fields: [`R`](key_0::R), [`W`](key_0::W)."]
pub type KEY_0 = crate::Reg<key_0::KEY_0_SPEC>;
#[doc = "ECDSA key data register 0"]
pub mod key_0;
#[doc = "ECDSA key data register 1\n\nRead-write, reset value `0`. Fields: [`R`](key_1::R), [`W`](key_1::W)."]
pub type KEY_1 = crate::Reg<key_1::KEY_1_SPEC>;
#[doc = "ECDSA key data register 1"]
pub mod key_1;
#[doc = "ECDSA key data register 2\n\nRead-write, reset value `0`. Fields: [`R`](key_2::R), [`W`](key_2::W)."]
pub type KEY_2 = crate::Reg<key_2::KEY_2_SPEC>;
#[doc = "ECDSA key data register 2"]
pub mod key_2;
#[doc = "ECDSA key data register 3\n\nRead-write, reset value `0`. Fields: [`R`](key_3::R), [`W`](key_3::W)."]
pub type KEY_3 = crate::Reg<key_3::KEY_3_SPEC>;
#[doc = "ECDSA key data register 3"]
pub mod key_3;
#[doc = "ECDSA key data register 4\n\nRead-write, reset value `0`. Fields: [`R`](key_4::R), [`W`](key_4::W)."]
pub type KEY_4 = crate::Reg<key_4::KEY_4_SPEC>;
#[doc = "ECDSA key data register 4"]
pub mod key_4;
#[doc = "ECDSA key data register 5\n\nRead-write, reset value `0`. Fields: [`R`](key_5::R), [`W`](key_5::W)."]
pub type KEY_5 = crate::Reg<key_5::KEY_5_SPEC>;
#[doc = "ECDSA key data register 5"]
pub mod key_5;
#[doc = "ECDSA key data register 6\n\nRead-write, reset value `0`. Fields: [`R`](key_6::R), [`W`](key_6::W)."]
pub type KEY_6 = crate::Reg<key_6::KEY_6_SPEC>;
#[doc = "ECDSA key data register 6"]
pub mod key_6;
#[doc = "ECDSA key data register 7\n\nRead-write, reset value `0`. Fields: [`R`](key_7::R), [`W`](key_7::W)."]
pub type KEY_7 = crate::Reg<key_7::KEY_7_SPEC>;
#[doc = "ECDSA key data register 7"]
pub mod key_7;
#[doc = "ECDSA key data register 8\n\nRead-write, reset value `0`. Fields: [`R`](key_8::R), [`W`](key_8::W)."]
pub type KEY_8 = crate::Reg<key_8::KEY_8_SPEC>;
#[doc = "ECDSA key data register 8"]
pub mod key_8;
#[doc = "ECDSA key data register 9\n\nRead-write, reset value `0`. Fields: [`R`](key_9::R), [`W`](key_9::W)."]
pub type KEY_9 = crate::Reg<key_9::KEY_9_SPEC>;
#[doc = "ECDSA key data register 9"]
pub mod key_9;
#[doc = "ECDSA key data register 10\n\nRead-write, reset value `0`. Fields: [`R`](key_10::R), [`W`](key_10::W)."]
pub type KEY_10 = crate::Reg<key_10::KEY_10_SPEC>;
#[doc = "ECDSA key data register 10"]
pub mod key_10;
#[doc = "ECDSA key data register 11\n\nRead-write, reset value `0`. Fields: [`R`](key_11::R), [`W`](key_11::W)."]
pub type KEY_11 = crate::Reg<key_11::KEY_11_SPEC>;
#[doc = "ECDSA key data register 11"]
pub mod key_11;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_8190`. Fields: [`R`](date::R), [`W`](date::W)."]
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
