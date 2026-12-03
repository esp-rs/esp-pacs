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
    #[doc = "0x04 - configure rng register"]
    #[inline(always)]
    pub const fn cfg(self) -> CFG {
        unsafe { <CFG>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - rng result sync register"]
    #[inline(always)]
    pub const fn data(self) -> DATA {
        unsafe { <DATA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x3fc - Date register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "configure rng register\n\nRead-write, reset value `0x0ffe`. Fields: [`R`](cfg::R), [`W`](cfg::W)."]
pub type CFG = crate::Reg<cfg::CFG_SPEC>;
#[doc = "configure rng register"]
pub mod cfg;
#[doc = "rng result sync register\n\nRead-only, reset value `0`. Fields: [`R`](data::R)."]
pub type DATA = crate::Reg<data::DATA_SPEC>;
#[doc = "rng result sync register"]
pub mod data;
pub use crate::dma::{date, DATE};
