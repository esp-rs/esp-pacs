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
    #[doc = "0x00..0x200 - Memory M"]
    #[inline(always)]
    pub const fn m_mem(self, n: usize) -> M_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <M_MEM>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x200 - Memory M"]
    #[inline(always)]
    pub fn m_mem_iter(self) -> crate::ArrayIter<M_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 128) }
    }
    #[doc = "0x200..0x400 - Memory Z"]
    #[inline(always)]
    pub const fn z_mem(self, n: usize) -> Z_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <Z_MEM>::from_ptr(self.ptr.wrapping_add(512 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x200..0x400 - Memory Z"]
    #[inline(always)]
    pub fn z_mem_iter(self) -> crate::ArrayIter<Z_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(512), 4, 128) }
    }
    #[doc = "0x400..0x600 - Memory Y"]
    #[inline(always)]
    pub const fn y_mem(self, n: usize) -> Y_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <Y_MEM>::from_ptr(self.ptr.wrapping_add(1024 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x400..0x600 - Memory Y"]
    #[inline(always)]
    pub fn y_mem_iter(self) -> crate::ArrayIter<Y_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1024), 4, 128) }
    }
    #[doc = "0x600..0x800 - Memory X"]
    #[inline(always)]
    pub const fn x_mem(self, n: usize) -> X_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <X_MEM>::from_ptr(self.ptr.wrapping_add(1536 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x600..0x800 - Memory X"]
    #[inline(always)]
    pub fn x_mem_iter(self) -> crate::ArrayIter<X_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1536), 4, 128) }
    }
    #[doc = "0x800 - RSA M' register"]
    #[inline(always)]
    pub const fn m_prime(self) -> M_PRIME {
        unsafe { <M_PRIME>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - RSA length mode register"]
    #[inline(always)]
    pub const fn mode(self) -> MODE {
        unsafe { <MODE>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x808 - RSA clean register"]
    #[inline(always)]
    pub const fn clean(self) -> CLEAN {
        unsafe { <CLEAN>::from_ptr(self.ptr.wrapping_add(2056).cast()) }
    }
    #[doc = "0x80c - Modular exponentiation trigger register."]
    #[inline(always)]
    pub const fn modexp_start(self) -> MODEXP_START {
        unsafe { <MODEXP_START>::from_ptr(self.ptr.wrapping_add(2060).cast()) }
    }
    #[doc = "0x810 - Modular multiplication trigger register."]
    #[inline(always)]
    pub const fn modmult_start(self) -> MODMULT_START {
        unsafe { <MODMULT_START>::from_ptr(self.ptr.wrapping_add(2064).cast()) }
    }
    #[doc = "0x814 - Normal multiplication trigger register."]
    #[inline(always)]
    pub const fn mult_start(self) -> MULT_START {
        unsafe { <MULT_START>::from_ptr(self.ptr.wrapping_add(2068).cast()) }
    }
    #[doc = "0x818 - RSA idle register"]
    #[inline(always)]
    pub const fn idle(self) -> IDLE {
        unsafe { <IDLE>::from_ptr(self.ptr.wrapping_add(2072).cast()) }
    }
    #[doc = "0x81c - RSA interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(2076).cast()) }
    }
    #[doc = "0x820 - CONSTANT_TIME option control register"]
    #[inline(always)]
    pub const fn constant_time(self) -> CONSTANT_TIME {
        unsafe { <CONSTANT_TIME>::from_ptr(self.ptr.wrapping_add(2080).cast()) }
    }
    #[doc = "0x824 - SEARCH option enable register"]
    #[inline(always)]
    pub const fn search_enable(self) -> SEARCH_ENABLE {
        unsafe { <SEARCH_ENABLE>::from_ptr(self.ptr.wrapping_add(2084).cast()) }
    }
    #[doc = "0x828 - RSA search position configure register"]
    #[inline(always)]
    pub const fn search_pos(self) -> SEARCH_POS {
        unsafe { <SEARCH_POS>::from_ptr(self.ptr.wrapping_add(2088).cast()) }
    }
    #[doc = "0x82c - RSA interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(2092).cast()) }
    }
    #[doc = "0x830 - RSA version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(2096).cast()) }
    }
}
#[doc = "Memory M\n\nWrite-only, reset value `0`. Fields: [`W`](m_mem::W)."]
pub type M_MEM = crate::Reg<m_mem::M_MEM_SPEC>;
#[doc = "Memory M"]
pub mod m_mem;
#[doc = "Memory Z\n\nRead-write, reset value `0`. Fields: [`R`](z_mem::R), [`W`](z_mem::W)."]
pub type Z_MEM = crate::Reg<z_mem::Z_MEM_SPEC>;
#[doc = "Memory Z"]
pub mod z_mem;
#[doc = "Memory Y\n\nWrite-only, reset value `0`. Fields: [`W`](y_mem::W)."]
pub type Y_MEM = crate::Reg<y_mem::Y_MEM_SPEC>;
#[doc = "Memory Y"]
pub mod y_mem;
#[doc = "Memory X\n\nWrite-only, reset value `0`. Fields: [`W`](x_mem::W)."]
pub type X_MEM = crate::Reg<x_mem::X_MEM_SPEC>;
#[doc = "Memory X"]
pub mod x_mem;
#[doc = "RSA M' register\n\nRead-write, reset value `0`. Fields: [`R`](m_prime::R), [`W`](m_prime::W)."]
pub type M_PRIME = crate::Reg<m_prime::M_PRIME_SPEC>;
#[doc = "RSA M' register"]
pub mod m_prime;
#[doc = "RSA length mode register\n\nRead-write, reset value `0`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = "RSA length mode register"]
pub mod mode;
#[doc = "RSA clean register\n\nRead-only, reset value `0`. Fields: [`R`](clean::R)."]
pub type CLEAN = crate::Reg<clean::CLEAN_SPEC>;
#[doc = "RSA clean register"]
pub mod clean;
#[doc = "Modular exponentiation trigger register.\n\nWrite-only, reset value `0`. Fields: [`W`](modexp_start::W)."]
pub type MODEXP_START = crate::Reg<modexp_start::MODEXP_START_SPEC>;
#[doc = "Modular exponentiation trigger register."]
pub mod modexp_start;
#[doc = "Modular multiplication trigger register.\n\nWrite-only, reset value `0`. Fields: [`W`](modmult_start::W)."]
pub type MODMULT_START = crate::Reg<modmult_start::MODMULT_START_SPEC>;
#[doc = "Modular multiplication trigger register."]
pub mod modmult_start;
#[doc = "Normal multiplication trigger register.\n\nWrite-only, reset value `0`. Fields: [`W`](mult_start::W)."]
pub type MULT_START = crate::Reg<mult_start::MULT_START_SPEC>;
#[doc = "Normal multiplication trigger register."]
pub mod mult_start;
#[doc = "RSA idle register\n\nRead-only, reset value `0`. Fields: [`R`](idle::R)."]
pub type IDLE = crate::Reg<idle::IDLE_SPEC>;
#[doc = "RSA idle register"]
pub mod idle;
#[doc = "RSA interrupt clear register\n\nRead-write, reset value `0`. Fields: [`R`](int_clr::R), [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "RSA interrupt clear register"]
pub mod int_clr;
#[doc = "CONSTANT_TIME option control register\n\nRead-write, reset value `0x01`. Fields: [`R`](constant_time::R), [`W`](constant_time::W)."]
pub type CONSTANT_TIME = crate::Reg<constant_time::CONSTANT_TIME_SPEC>;
#[doc = "CONSTANT_TIME option control register"]
pub mod constant_time;
#[doc = "SEARCH option enable register\n\nRead-write, reset value `0`. Fields: [`R`](search_enable::R), [`W`](search_enable::W)."]
pub type SEARCH_ENABLE = crate::Reg<search_enable::SEARCH_ENABLE_SPEC>;
#[doc = "SEARCH option enable register"]
pub mod search_enable;
#[doc = "RSA search position configure register\n\nRead-write, reset value `0`. Fields: [`R`](search_pos::R), [`W`](search_pos::W)."]
pub type SEARCH_POS = crate::Reg<search_pos::SEARCH_POS_SPEC>;
#[doc = "RSA search position configure register"]
pub mod search_pos;
#[doc = "RSA interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "RSA interrupt enable register"]
pub mod int_ena;
pub use crate::aes::{date, DATE};
