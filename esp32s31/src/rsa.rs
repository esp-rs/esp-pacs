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
    #[doc = "0x00..0x200 - Represents M"]
    #[inline(always)]
    pub const fn m_mem(self, n: usize) -> M_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <M_MEM>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x200 - Represents M"]
    #[inline(always)]
    pub fn m_mem_iter(self) -> crate::ArrayIter<M_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 128) }
    }
    #[doc = "0x200..0x400 - Represents Z"]
    #[inline(always)]
    pub const fn z_mem(self, n: usize) -> Z_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <Z_MEM>::from_ptr(self.ptr.wrapping_add(512 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x200..0x400 - Represents Z"]
    #[inline(always)]
    pub fn z_mem_iter(self) -> crate::ArrayIter<Z_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(512), 4, 128) }
    }
    #[doc = "0x400..0x600 - Represents Y"]
    #[inline(always)]
    pub const fn y_mem(self, n: usize) -> Y_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <Y_MEM>::from_ptr(self.ptr.wrapping_add(1024 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x400..0x600 - Represents Y"]
    #[inline(always)]
    pub fn y_mem_iter(self) -> crate::ArrayIter<Y_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1024), 4, 128) }
    }
    #[doc = "0x600..0x800 - Represents X"]
    #[inline(always)]
    pub const fn x_mem(self, n: usize) -> X_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <X_MEM>::from_ptr(self.ptr.wrapping_add(1536 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x600..0x800 - Represents X"]
    #[inline(always)]
    pub fn x_mem_iter(self) -> crate::ArrayIter<X_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1536), 4, 128) }
    }
    #[doc = "0x800 - Represents M'"]
    #[inline(always)]
    pub const fn m_prime(self) -> M_PRIME {
        unsafe { <M_PRIME>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - Configures RSA length"]
    #[inline(always)]
    pub const fn mode(self) -> MODE {
        unsafe { <MODE>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x808 - RSA initialization status"]
    #[inline(always)]
    pub const fn query_clean(self) -> QUERY_CLEAN {
        unsafe { <QUERY_CLEAN>::from_ptr(self.ptr.wrapping_add(2056).cast()) }
    }
    #[doc = "0x80c - Starts modular exponentiation"]
    #[inline(always)]
    pub const fn set_start_modexp(self) -> SET_START_MODEXP {
        unsafe { <SET_START_MODEXP>::from_ptr(self.ptr.wrapping_add(2060).cast()) }
    }
    #[doc = "0x810 - Starts modular multiplication"]
    #[inline(always)]
    pub const fn set_start_modmult(self) -> SET_START_MODMULT {
        unsafe { <SET_START_MODMULT>::from_ptr(self.ptr.wrapping_add(2064).cast()) }
    }
    #[doc = "0x814 - Starts multiplication"]
    #[inline(always)]
    pub const fn set_start_mult(self) -> SET_START_MULT {
        unsafe { <SET_START_MULT>::from_ptr(self.ptr.wrapping_add(2068).cast()) }
    }
    #[doc = "0x818 - Represents the RSA status"]
    #[inline(always)]
    pub const fn query_idle(self) -> QUERY_IDLE {
        unsafe { <QUERY_IDLE>::from_ptr(self.ptr.wrapping_add(2072).cast()) }
    }
    #[doc = "0x81c - Clears RSA interrupt"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(2076).cast()) }
    }
    #[doc = "0x820 - Configures the constant_time option"]
    #[inline(always)]
    pub const fn constant_time(self) -> CONSTANT_TIME {
        unsafe { <CONSTANT_TIME>::from_ptr(self.ptr.wrapping_add(2080).cast()) }
    }
    #[doc = "0x824 - Configures the search option"]
    #[inline(always)]
    pub const fn search_enable(self) -> SEARCH_ENABLE {
        unsafe { <SEARCH_ENABLE>::from_ptr(self.ptr.wrapping_add(2084).cast()) }
    }
    #[doc = "0x828 - Configures the search position"]
    #[inline(always)]
    pub const fn search_pos(self) -> SEARCH_POS {
        unsafe { <SEARCH_POS>::from_ptr(self.ptr.wrapping_add(2088).cast()) }
    }
    #[doc = "0x82c - Enables the RSA interrupt"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(2092).cast()) }
    }
    #[doc = "0x830 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(2096).cast()) }
    }
    #[doc = "0x834 - RSA mem clk force register"]
    #[inline(always)]
    pub const fn clk_force_on(self) -> CLK_FORCE_ON {
        unsafe { <CLK_FORCE_ON>::from_ptr(self.ptr.wrapping_add(2100).cast()) }
    }
    #[doc = "0x838 - RSA free state register"]
    #[inline(always)]
    pub const fn free(self) -> FREE {
        unsafe { <FREE>::from_ptr(self.ptr.wrapping_add(2104).cast()) }
    }
}
#[doc = "Represents M\n\nWrite-only, reset value `0`. Fields: [`W`](m_mem::W)."]
pub type M_MEM = crate::Reg<m_mem::M_MEM_SPEC>;
#[doc = "Represents M"]
pub mod m_mem;
#[doc = "Represents Z\n\nRead-write, reset value `0`. Fields: [`R`](z_mem::R), [`W`](z_mem::W)."]
pub type Z_MEM = crate::Reg<z_mem::Z_MEM_SPEC>;
#[doc = "Represents Z"]
pub mod z_mem;
#[doc = "Represents Y\n\nWrite-only, reset value `0`. Fields: [`W`](y_mem::W)."]
pub type Y_MEM = crate::Reg<y_mem::Y_MEM_SPEC>;
#[doc = "Represents Y"]
pub mod y_mem;
#[doc = "Represents X\n\nWrite-only, reset value `0`. Fields: [`W`](x_mem::W)."]
pub type X_MEM = crate::Reg<x_mem::X_MEM_SPEC>;
#[doc = "Represents X"]
pub mod x_mem;
#[doc = "Represents M'\n\nRead-write, reset value `0`. Fields: [`R`](m_prime::R), [`W`](m_prime::W)."]
pub type M_PRIME = crate::Reg<m_prime::M_PRIME_SPEC>;
#[doc = "Represents M'"]
pub mod m_prime;
#[doc = "Configures RSA length\n\nRead-write, reset value `0`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = "Configures RSA length"]
pub mod mode;
#[doc = "RSA initialization status\n\nRead-only, reset value `0`. Fields: [`R`](query_clean::R)."]
pub type QUERY_CLEAN = crate::Reg<query_clean::QUERY_CLEAN_SPEC>;
#[doc = "RSA initialization status"]
pub mod query_clean;
#[doc = "Starts modular exponentiation\n\nWrite-only, reset value `0`. Fields: [`W`](set_start_modexp::W)."]
pub type SET_START_MODEXP = crate::Reg<set_start_modexp::SET_START_MODEXP_SPEC>;
#[doc = "Starts modular exponentiation"]
pub mod set_start_modexp;
#[doc = "Starts modular multiplication\n\nWrite-only, reset value `0`. Fields: [`W`](set_start_modmult::W)."]
pub type SET_START_MODMULT = crate::Reg<set_start_modmult::SET_START_MODMULT_SPEC>;
#[doc = "Starts modular multiplication"]
pub mod set_start_modmult;
#[doc = "Starts multiplication\n\nWrite-only, reset value `0`. Fields: [`W`](set_start_mult::W)."]
pub type SET_START_MULT = crate::Reg<set_start_mult::SET_START_MULT_SPEC>;
#[doc = "Starts multiplication"]
pub mod set_start_mult;
#[doc = "Represents the RSA status\n\nRead-only, reset value `0`. Fields: [`R`](query_idle::R)."]
pub type QUERY_IDLE = crate::Reg<query_idle::QUERY_IDLE_SPEC>;
#[doc = "Represents the RSA status"]
pub mod query_idle;
#[doc = "Clears RSA interrupt\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Clears RSA interrupt"]
pub mod int_clr;
#[doc = "Configures the constant_time option\n\nRead-write, reset value `0x01`. Fields: [`R`](constant_time::R), [`W`](constant_time::W)."]
pub type CONSTANT_TIME = crate::Reg<constant_time::CONSTANT_TIME_SPEC>;
#[doc = "Configures the constant_time option"]
pub mod constant_time;
#[doc = "Configures the search option\n\nRead-write, reset value `0`. Fields: [`R`](search_enable::R), [`W`](search_enable::W)."]
pub type SEARCH_ENABLE = crate::Reg<search_enable::SEARCH_ENABLE_SPEC>;
#[doc = "Configures the search option"]
pub mod search_enable;
#[doc = "Configures the search position\n\nRead-write, reset value `0`. Fields: [`R`](search_pos::R), [`W`](search_pos::W)."]
pub type SEARCH_POS = crate::Reg<search_pos::SEARCH_POS_SPEC>;
#[doc = "Configures the search position"]
pub mod search_pos;
#[doc = "Enables the RSA interrupt\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Enables the RSA interrupt"]
pub mod int_ena;
#[doc = "Version control register\n\nRead-write, reset value `0x2025_0619`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
#[doc = "RSA mem clk force register\n\nRead-write, reset value `0`. Fields: [`R`](clk_force_on::R), [`W`](clk_force_on::W)."]
pub type CLK_FORCE_ON = crate::Reg<clk_force_on::CLK_FORCE_ON_SPEC>;
#[doc = "RSA mem clk force register"]
pub mod clk_force_on;
#[doc = "RSA free state register\n\nRead-write, reset value `0x01`. Fields: [`R`](free::R), [`W`](free::W)."]
pub type FREE = crate::Reg<free::FREE_SPEC>;
#[doc = "RSA free state register"]
pub mod free;
