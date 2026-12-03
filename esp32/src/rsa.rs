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
    #[doc = "0x800 - "]
    #[inline(always)]
    pub const fn m_prime(self) -> M_PRIME {
        unsafe { <M_PRIME>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - "]
    #[inline(always)]
    pub const fn modexp_mode(self) -> MODEXP_MODE {
        unsafe { <MODEXP_MODE>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x808 - "]
    #[inline(always)]
    pub const fn modexp_start(self) -> MODEXP_START {
        unsafe { <MODEXP_START>::from_ptr(self.ptr.wrapping_add(2056).cast()) }
    }
    #[doc = "0x80c - "]
    #[inline(always)]
    pub const fn mult_mode(self) -> MULT_MODE {
        unsafe { <MULT_MODE>::from_ptr(self.ptr.wrapping_add(2060).cast()) }
    }
    #[doc = "0x810 - "]
    #[inline(always)]
    pub const fn mult_start(self) -> MULT_START {
        unsafe { <MULT_START>::from_ptr(self.ptr.wrapping_add(2064).cast()) }
    }
    #[doc = "0x814 - "]
    #[inline(always)]
    pub const fn interrupt(self) -> INTERRUPT {
        unsafe { <INTERRUPT>::from_ptr(self.ptr.wrapping_add(2068).cast()) }
    }
    #[doc = "0x818 - "]
    #[inline(always)]
    pub const fn clean(self) -> CLEAN {
        unsafe { <CLEAN>::from_ptr(self.ptr.wrapping_add(2072).cast()) }
    }
}
#[doc = "Represents M\n\nRead-write, reset value `0`. Fields: [`R`](m_mem::R), [`W`](m_mem::W)."]
pub type M_MEM = crate::Reg<m_mem::M_MEM_SPEC>;
#[doc = "Represents M"]
pub mod m_mem;
#[doc = "Represents Z\n\nRead-write, reset value `0`. Fields: [`R`](z_mem::R), [`W`](z_mem::W)."]
pub type Z_MEM = crate::Reg<z_mem::Z_MEM_SPEC>;
#[doc = "Represents Z"]
pub mod z_mem;
#[doc = "Represents Y\n\nRead-write, reset value `0`. Fields: [`R`](y_mem::R), [`W`](y_mem::W)."]
pub type Y_MEM = crate::Reg<y_mem::Y_MEM_SPEC>;
#[doc = "Represents Y"]
pub mod y_mem;
#[doc = "Represents X\n\nRead-write, reset value `0`. Fields: [`R`](x_mem::R), [`W`](x_mem::W)."]
pub type X_MEM = crate::Reg<x_mem::X_MEM_SPEC>;
#[doc = "Represents X"]
pub mod x_mem;
#[doc = "Read-write, reset value `0`. Fields: [`R`](m_prime::R), [`W`](m_prime::W)."]
pub type M_PRIME = crate::Reg<m_prime::M_PRIME_SPEC>;
#[doc = ""]
pub mod m_prime;
#[doc = "Read-write, reset value `0`. Fields: [`R`](modexp_mode::R), [`W`](modexp_mode::W)."]
pub type MODEXP_MODE = crate::Reg<modexp_mode::MODEXP_MODE_SPEC>;
#[doc = ""]
pub mod modexp_mode;
#[doc = "Write-only, reset value `0`. Fields: [`W`](modexp_start::W)."]
pub type MODEXP_START = crate::Reg<modexp_start::MODEXP_START_SPEC>;
#[doc = ""]
pub mod modexp_start;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mult_mode::R), [`W`](mult_mode::W)."]
pub type MULT_MODE = crate::Reg<mult_mode::MULT_MODE_SPEC>;
#[doc = ""]
pub mod mult_mode;
#[doc = "Write-only, reset value `0`. Fields: [`W`](mult_start::W)."]
pub type MULT_START = crate::Reg<mult_start::MULT_START_SPEC>;
#[doc = ""]
pub mod mult_start;
#[doc = "Read-write, reset value `0`. Fields: [`R`](interrupt::R), [`W`](interrupt::W)."]
pub type INTERRUPT = crate::Reg<interrupt::INTERRUPT_SPEC>;
#[doc = ""]
pub mod interrupt;
#[doc = "Read-only, reset value `0`. Fields: [`R`](clean::R)."]
pub type CLEAN = crate::Reg<clean::CLEAN_SPEC>;
#[doc = ""]
pub mod clean;
