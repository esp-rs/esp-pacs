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
    #[doc = "0x00 - configure rng register"]
    #[inline(always)]
    pub const fn cfg(self) -> CFG {
        unsafe { <CFG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - RNG result register"]
    #[inline(always)]
    pub const fn data(self) -> DATA {
        unsafe { <DATA>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - rng rstn register"]
    #[inline(always)]
    pub const fn rstn(self) -> RSTN {
        unsafe { <RSTN>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
}
#[doc = "configure rng register\n\nRead-write, reset value `0x03fe`. Fields: [`R`](cfg::R), [`W`](cfg::W)."]
pub type CFG = crate::Reg<cfg::CFG_SPEC>;
#[doc = "configure rng register"]
pub mod cfg;
#[doc = "RNG result register\n\nRead-only, reset value `0`. Fields: [`R`](data::R)."]
pub type DATA = crate::Reg<data::DATA_SPEC>;
#[doc = "RNG result register"]
pub mod data;
#[doc = "rng rstn register\n\nRead-write, reset value `0x01`. Fields: [`R`](rstn::R), [`W`](rstn::W)."]
pub type RSTN = crate::Reg<rstn::RSTN_SPEC>;
#[doc = "rng rstn register"]
pub mod rstn;
#[doc = "Read-write, reset value `0x0025_0103`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = ""]
pub mod date;
