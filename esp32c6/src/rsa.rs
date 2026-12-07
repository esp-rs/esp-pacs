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
    #[doc = "0x00..0x180 - The memory that stores M"]
    #[inline(always)]
    pub const fn m_mem(self, n: usize) -> M_MEM {
        #[allow(clippy::no_effect)]
        [(); 96][n];
        unsafe { <M_MEM>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x180 - The memory that stores M"]
    #[inline(always)]
    pub fn m_mem_iter(self) -> crate::ArrayIter<M_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 96) }
    }
    #[doc = "0x200..0x380 - The memory that stores Z"]
    #[inline(always)]
    pub const fn z_mem(self, n: usize) -> Z_MEM {
        #[allow(clippy::no_effect)]
        [(); 96][n];
        unsafe { <Z_MEM>::from_ptr(self.ptr.wrapping_add(512 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x200..0x380 - The memory that stores Z"]
    #[inline(always)]
    pub fn z_mem_iter(self) -> crate::ArrayIter<Z_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(512), 4, 96) }
    }
    #[doc = "0x400..0x580 - The memory that stores Y"]
    #[inline(always)]
    pub const fn y_mem(self, n: usize) -> Y_MEM {
        #[allow(clippy::no_effect)]
        [(); 96][n];
        unsafe { <Y_MEM>::from_ptr(self.ptr.wrapping_add(1024 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x400..0x580 - The memory that stores Y"]
    #[inline(always)]
    pub fn y_mem_iter(self) -> crate::ArrayIter<Y_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1024), 4, 96) }
    }
    #[doc = "0x600..0x780 - The memory that stores X"]
    #[inline(always)]
    pub const fn x_mem(self, n: usize) -> X_MEM {
        #[allow(clippy::no_effect)]
        [(); 96][n];
        unsafe { <X_MEM>::from_ptr(self.ptr.wrapping_add(1536 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x600..0x780 - The memory that stores X"]
    #[inline(always)]
    pub fn x_mem_iter(self) -> crate::ArrayIter<X_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1536), 4, 96) }
    }
    #[doc = "0x800 - RSA M_prime register"]
    #[inline(always)]
    pub const fn m_prime(self) -> M_PRIME {
        unsafe { <M_PRIME>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - RSA mode register"]
    #[inline(always)]
    pub const fn mode(self) -> MODE {
        unsafe { <MODE>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x808 - RSA query clean register"]
    #[inline(always)]
    pub const fn query_clean(self) -> QUERY_CLEAN {
        unsafe { <QUERY_CLEAN>::from_ptr(self.ptr.wrapping_add(2056).cast()) }
    }
    #[doc = "0x80c - RSA modular exponentiation trigger register."]
    #[inline(always)]
    pub const fn set_start_modexp(self) -> SET_START_MODEXP {
        unsafe { <SET_START_MODEXP>::from_ptr(self.ptr.wrapping_add(2060).cast()) }
    }
    #[doc = "0x810 - RSA modular multiplication trigger register."]
    #[inline(always)]
    pub const fn set_start_modmult(self) -> SET_START_MODMULT {
        unsafe { <SET_START_MODMULT>::from_ptr(self.ptr.wrapping_add(2064).cast()) }
    }
    #[doc = "0x814 - RSA normal multiplication trigger register."]
    #[inline(always)]
    pub const fn set_start_mult(self) -> SET_START_MULT {
        unsafe { <SET_START_MULT>::from_ptr(self.ptr.wrapping_add(2068).cast()) }
    }
    #[doc = "0x818 - RSA query idle register"]
    #[inline(always)]
    pub const fn query_idle(self) -> QUERY_IDLE {
        unsafe { <QUERY_IDLE>::from_ptr(self.ptr.wrapping_add(2072).cast()) }
    }
    #[doc = "0x81c - RSA interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(2076).cast()) }
    }
    #[doc = "0x820 - RSA constant time option register"]
    #[inline(always)]
    pub const fn constant_time(self) -> CONSTANT_TIME {
        unsafe { <CONSTANT_TIME>::from_ptr(self.ptr.wrapping_add(2080).cast()) }
    }
    #[doc = "0x824 - RSA search option"]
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
#[doc = "The memory that stores M\n\nRead-write, reset value `0`. Fields: [`R`](m_mem::R), [`W`](m_mem::W)."]
pub type M_MEM = crate::Reg<m_mem::M_MEM_SPEC>;
#[doc = "The memory that stores M"]
pub mod m_mem;
#[doc = "The memory that stores Z\n\nRead-write, reset value `0`. Fields: [`R`](z_mem::R), [`W`](z_mem::W)."]
pub type Z_MEM = crate::Reg<z_mem::Z_MEM_SPEC>;
#[doc = "The memory that stores Z"]
pub mod z_mem;
#[doc = "The memory that stores Y\n\nRead-write, reset value `0`. Fields: [`R`](y_mem::R), [`W`](y_mem::W)."]
pub type Y_MEM = crate::Reg<y_mem::Y_MEM_SPEC>;
#[doc = "The memory that stores Y"]
pub mod y_mem;
#[doc = "The memory that stores X\n\nRead-write, reset value `0`. Fields: [`R`](x_mem::R), [`W`](x_mem::W)."]
pub type X_MEM = crate::Reg<x_mem::X_MEM_SPEC>;
#[doc = "The memory that stores X"]
pub mod x_mem;
#[doc = "RSA M_prime register\n\nRead-write, reset value `0`. Fields: [`R`](m_prime::R), [`W`](m_prime::W)."]
pub type M_PRIME = crate::Reg<m_prime::M_PRIME_SPEC>;
#[doc = "RSA M_prime register"]
pub mod m_prime;
#[doc = "RSA mode register\n\nRead-write, reset value `0`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = "RSA mode register"]
pub mod mode;
#[doc = "RSA query clean register\n\nRead-only, reset value `0`. Fields: [`R`](query_clean::R)."]
pub type QUERY_CLEAN = crate::Reg<query_clean::QUERY_CLEAN_SPEC>;
#[doc = "RSA query clean register"]
pub mod query_clean;
#[doc = "RSA modular exponentiation trigger register.\n\nWrite-only, reset value `0`. Fields: [`W`](set_start_modexp::W)."]
pub type SET_START_MODEXP = crate::Reg<set_start_modexp::SET_START_MODEXP_SPEC>;
#[doc = "RSA modular exponentiation trigger register."]
pub mod set_start_modexp;
#[doc = "RSA modular multiplication trigger register.\n\nWrite-only, reset value `0`. Fields: [`W`](set_start_modmult::W)."]
pub type SET_START_MODMULT = crate::Reg<set_start_modmult::SET_START_MODMULT_SPEC>;
#[doc = "RSA modular multiplication trigger register."]
pub mod set_start_modmult;
#[doc = "RSA normal multiplication trigger register.\n\nWrite-only, reset value `0`. Fields: [`W`](set_start_mult::W)."]
pub type SET_START_MULT = crate::Reg<set_start_mult::SET_START_MULT_SPEC>;
#[doc = "RSA normal multiplication trigger register."]
pub mod set_start_mult;
#[doc = "RSA query idle register\n\nRead-only, reset value `0`. Fields: [`R`](query_idle::R)."]
pub type QUERY_IDLE = crate::Reg<query_idle::QUERY_IDLE_SPEC>;
#[doc = "RSA query idle register"]
pub mod query_idle;
#[doc = "RSA interrupt clear register\n\nRead-write, reset value `0`. Fields: [`R`](int_clr::R), [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "RSA interrupt clear register"]
pub mod int_clr;
#[doc = "RSA constant time option register\n\nRead-write, reset value `0x01`. Fields: [`R`](constant_time::R), [`W`](constant_time::W)."]
pub type CONSTANT_TIME = crate::Reg<constant_time::CONSTANT_TIME_SPEC>;
#[doc = "RSA constant time option register"]
pub mod constant_time;
#[doc = "RSA search option\n\nRead-write, reset value `0`. Fields: [`R`](search_enable::R), [`W`](search_enable::W)."]
pub type SEARCH_ENABLE = crate::Reg<search_enable::SEARCH_ENABLE_SPEC>;
#[doc = "RSA search option"]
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
