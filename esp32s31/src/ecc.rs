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
    #[doc = "0x0c - ECC raw interrupt status register"]
    #[inline(always)]
    pub const fn mult_int_raw(self) -> MULT_INT_RAW {
        unsafe { <MULT_INT_RAW>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - ECC masked interrupt status register"]
    #[inline(always)]
    pub const fn mult_int_st(self) -> MULT_INT_ST {
        unsafe { <MULT_INT_ST>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - ECC interrupt enable register"]
    #[inline(always)]
    pub const fn mult_int_ena(self) -> MULT_INT_ENA {
        unsafe { <MULT_INT_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - ECC interrupt clear register"]
    #[inline(always)]
    pub const fn mult_int_clr(self) -> MULT_INT_CLR {
        unsafe { <MULT_INT_CLR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - ECC configuration register"]
    #[inline(always)]
    pub const fn mult_conf(self) -> MULT_CONF {
        unsafe { <MULT_CONF>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - ECC free status register"]
    #[inline(always)]
    pub const fn mult_free(self) -> MULT_FREE {
        unsafe { <MULT_FREE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn mult_date(self) -> MULT_DATE {
        unsafe { <MULT_DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100..0x130 - The memory that stores k."]
    #[inline(always)]
    pub const fn k_mem(self, n: usize) -> K_MEM {
        #[allow(clippy::no_effect)]
        [(); 12][n];
        unsafe { <K_MEM>::from_ptr(self.ptr.wrapping_add(256 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x130 - The memory that stores k."]
    #[inline(always)]
    pub fn k_mem_iter(self) -> crate::ArrayIter<K_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 4, 12) }
    }
    #[doc = "0x130..0x160 - The memory that stores Px."]
    #[inline(always)]
    pub const fn px_mem(self, n: usize) -> PX_MEM {
        #[allow(clippy::no_effect)]
        [(); 12][n];
        unsafe { <PX_MEM>::from_ptr(self.ptr.wrapping_add(304 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x130..0x160 - The memory that stores Px."]
    #[inline(always)]
    pub fn px_mem_iter(self) -> crate::ArrayIter<PX_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(304), 4, 12) }
    }
    #[doc = "0x160..0x190 - The memory that stores Py."]
    #[inline(always)]
    pub const fn py_mem(self, n: usize) -> PY_MEM {
        #[allow(clippy::no_effect)]
        [(); 12][n];
        unsafe { <PY_MEM>::from_ptr(self.ptr.wrapping_add(352 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x160..0x190 - The memory that stores Py."]
    #[inline(always)]
    pub fn py_mem_iter(self) -> crate::ArrayIter<PY_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(352), 4, 12) }
    }
    #[doc = "0x190..0x1c0 - The memory that stores Qx."]
    #[inline(always)]
    pub const fn qx_mem(self, n: usize) -> QX_MEM {
        #[allow(clippy::no_effect)]
        [(); 12][n];
        unsafe { <QX_MEM>::from_ptr(self.ptr.wrapping_add(400 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x190..0x1c0 - The memory that stores Qx."]
    #[inline(always)]
    pub fn qx_mem_iter(self) -> crate::ArrayIter<QX_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(400), 4, 12) }
    }
    #[doc = "0x1c0..0x1f0 - The memory that stores Qy."]
    #[inline(always)]
    pub const fn qy_mem(self, n: usize) -> QY_MEM {
        #[allow(clippy::no_effect)]
        [(); 12][n];
        unsafe { <QY_MEM>::from_ptr(self.ptr.wrapping_add(448 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1c0..0x1f0 - The memory that stores Qy."]
    #[inline(always)]
    pub fn qy_mem_iter(self) -> crate::ArrayIter<QY_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(448), 4, 12) }
    }
    #[doc = "0x1f0..0x220 - The memory that stores Qz."]
    #[inline(always)]
    pub const fn qz_mem(self, n: usize) -> QZ_MEM {
        #[allow(clippy::no_effect)]
        [(); 12][n];
        unsafe { <QZ_MEM>::from_ptr(self.ptr.wrapping_add(496 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1f0..0x220 - The memory that stores Qz."]
    #[inline(always)]
    pub fn qz_mem_iter(self) -> crate::ArrayIter<QZ_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(496), 4, 12) }
    }
}
#[doc = "ECC raw interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](mult_int_raw::R)."]
pub type MULT_INT_RAW = crate::Reg<mult_int_raw::MULT_INT_RAW_SPEC>;
#[doc = "ECC raw interrupt status register"]
pub mod mult_int_raw;
#[doc = "ECC masked interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](mult_int_st::R)."]
pub type MULT_INT_ST = crate::Reg<mult_int_st::MULT_INT_ST_SPEC>;
#[doc = "ECC masked interrupt status register"]
pub mod mult_int_st;
#[doc = "ECC interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](mult_int_ena::R), [`W`](mult_int_ena::W)."]
pub type MULT_INT_ENA = crate::Reg<mult_int_ena::MULT_INT_ENA_SPEC>;
#[doc = "ECC interrupt enable register"]
pub mod mult_int_ena;
#[doc = "ECC interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](mult_int_clr::W)."]
pub type MULT_INT_CLR = crate::Reg<mult_int_clr::MULT_INT_CLR_SPEC>;
#[doc = "ECC interrupt clear register"]
pub mod mult_int_clr;
#[doc = "ECC configuration register\n\nRead-write, reset value `0`. Fields: [`R`](mult_conf::R), [`W`](mult_conf::W)."]
pub type MULT_CONF = crate::Reg<mult_conf::MULT_CONF_SPEC>;
#[doc = "ECC configuration register"]
pub mod mult_conf;
#[doc = "ECC free status register\n\nRead-write, reset value `0x01`. Fields: [`R`](mult_free::R), [`W`](mult_free::W)."]
pub type MULT_FREE = crate::Reg<mult_free::MULT_FREE_SPEC>;
#[doc = "ECC free status register"]
pub mod mult_free;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_6190`. Fields: [`R`](mult_date::R), [`W`](mult_date::W)."]
pub type MULT_DATE = crate::Reg<mult_date::MULT_DATE_SPEC>;
#[doc = "Version control register"]
pub mod mult_date;
#[doc = "The memory that stores k.\n\nRead-write, reset value `0`. Fields: [`R`](k_mem::R), [`W`](k_mem::W)."]
pub type K_MEM = crate::Reg<k_mem::K_MEM_SPEC>;
#[doc = "The memory that stores k."]
pub mod k_mem;
#[doc = "The memory that stores Px.\n\nRead-write, reset value `0`. Fields: [`R`](px_mem::R), [`W`](px_mem::W)."]
pub type PX_MEM = crate::Reg<px_mem::PX_MEM_SPEC>;
#[doc = "The memory that stores Px."]
pub mod px_mem;
#[doc = "The memory that stores Py.\n\nRead-write, reset value `0`. Fields: [`R`](py_mem::R), [`W`](py_mem::W)."]
pub type PY_MEM = crate::Reg<py_mem::PY_MEM_SPEC>;
#[doc = "The memory that stores Py."]
pub mod py_mem;
#[doc = "The memory that stores Qx.\n\nRead-write, reset value `0`. Fields: [`R`](qx_mem::R), [`W`](qx_mem::W)."]
pub type QX_MEM = crate::Reg<qx_mem::QX_MEM_SPEC>;
#[doc = "The memory that stores Qx."]
pub mod qx_mem;
#[doc = "The memory that stores Qy.\n\nRead-write, reset value `0`. Fields: [`R`](qy_mem::R), [`W`](qy_mem::W)."]
pub type QY_MEM = crate::Reg<qy_mem::QY_MEM_SPEC>;
#[doc = "The memory that stores Qy."]
pub mod qy_mem;
#[doc = "The memory that stores Qz.\n\nRead-write, reset value `0`. Fields: [`R`](qz_mem::R), [`W`](qz_mem::W)."]
pub type QZ_MEM = crate::Reg<qz_mem::QZ_MEM_SPEC>;
#[doc = "The memory that stores Qz."]
pub mod qz_mem;
