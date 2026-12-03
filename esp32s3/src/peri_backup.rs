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
    #[doc = "0x00 - x"]
    #[inline(always)]
    pub const fn config(self) -> CONFIG {
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - x"]
    #[inline(always)]
    pub const fn apb_addr(self) -> APB_ADDR {
        unsafe { <APB_ADDR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - x"]
    #[inline(always)]
    pub const fn mem_addr(self) -> MEM_ADDR {
        unsafe { <MEM_ADDR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c..0x1c - x"]
    #[inline(always)]
    pub const fn reg_map(self, n: usize) -> REG_MAP {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <REG_MAP>::from_ptr(self.ptr.wrapping_add(12 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x1c - x"]
    #[inline(always)]
    pub fn reg_map_iter(self) -> crate::ArrayIter<REG_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(12), 4, 4) }
    }
    #[doc = "0x1c - x"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - x"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - x"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - x"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0xfc - x"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "x\n\nRead-write, reset value `0x6480`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = "x"]
pub mod config;
#[doc = "x\n\nRead-write, reset value `0`. Fields: [`R`](apb_addr::R), [`W`](apb_addr::W)."]
pub type APB_ADDR = crate::Reg<apb_addr::APB_ADDR_SPEC>;
#[doc = "x"]
pub mod apb_addr;
#[doc = "x\n\nRead-write, reset value `0`. Fields: [`R`](mem_addr::R), [`W`](mem_addr::W)."]
pub type MEM_ADDR = crate::Reg<mem_addr::MEM_ADDR_SPEC>;
#[doc = "x"]
pub mod mem_addr;
#[doc = "x\n\nRead-write, reset value `0`. Fields: [`R`](reg_map::R), [`W`](reg_map::W)."]
pub type REG_MAP = crate::Reg<reg_map::REG_MAP_SPEC>;
#[doc = "x"]
pub mod reg_map;
#[doc = "x\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "x"]
pub mod int_raw;
#[doc = "x\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "x"]
pub mod int_st;
#[doc = "x\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "x"]
pub mod int_ena;
#[doc = "x\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "x"]
pub mod int_clr;
pub use crate::aes::{date, DATE};
