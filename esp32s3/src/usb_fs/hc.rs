#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster HC%s, containing HCCHAR?, HCINT?, HCINTMSK?, HCTSIZ?, HCDMA?, HCDMAB?"]
pub struct HC {
    ptr: *mut u8,
}
unsafe impl Send for HC {}
unsafe impl crate::FromPtr for HC {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl HC {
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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn char(self) -> CHAR {
        unsafe { <CHAR>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn int(self) -> INT {
        unsafe { <INT>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn intmsk(self) -> INTMSK {
        unsafe { <INTMSK>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn tsiz(self) -> TSIZ {
        unsafe { <TSIZ>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn dma(self) -> DMA {
        unsafe { <DMA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn dmab(self) -> DMAB {
        unsafe { <DMAB>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](char::R), [`W`](char::W)."]
pub type CHAR = crate::Reg<char::CHAR_SPEC>;
#[doc = ""]
pub mod char;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int::R), [`W`](int::W)."]
pub type INT = crate::Reg<int::INT_SPEC>;
#[doc = ""]
pub mod int;
#[doc = "Read-write, reset value `0`. Fields: [`R`](intmsk::R), [`W`](intmsk::W)."]
pub type INTMSK = crate::Reg<intmsk::INTMSK_SPEC>;
#[doc = ""]
pub mod intmsk;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tsiz::R), [`W`](tsiz::W)."]
pub type TSIZ = crate::Reg<tsiz::TSIZ_SPEC>;
#[doc = ""]
pub mod tsiz;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma::R), [`W`](dma::W)."]
pub type DMA = crate::Reg<dma::DMA_SPEC>;
#[doc = ""]
pub mod dma;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dmab::R)."]
pub type DMAB = crate::Reg<dmab::DMAB_SPEC>;
#[doc = ""]
pub mod dmab;
