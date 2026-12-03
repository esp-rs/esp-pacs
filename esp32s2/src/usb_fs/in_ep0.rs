#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Device IN endpoint 0"]
pub struct IN_EP0 {
    ptr: *mut u8,
}
unsafe impl Send for IN_EP0 {}
unsafe impl crate::FromPtr for IN_EP0 {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl IN_EP0 {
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
    pub const fn diepctl(self) -> DIEPCTL {
        unsafe { <DIEPCTL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn diepint(self) -> DIEPINT {
        unsafe { <DIEPINT>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn dieptsiz(self) -> DIEPTSIZ {
        unsafe { <DIEPTSIZ>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn diepdma(self) -> DIEPDMA {
        unsafe { <DIEPDMA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn dtxfsts(self) -> DTXFSTS {
        unsafe { <DTXFSTS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn diepdmab(self) -> DIEPDMAB {
        unsafe { <DIEPDMAB>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
}
#[doc = "Read-write, reset value `0x8000`. Fields: [`R`](diepctl::R), [`W`](diepctl::W)."]
pub type DIEPCTL = crate::Reg<diepctl::DIEPCTL_SPEC>;
#[doc = ""]
pub mod diepctl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](diepint::R), [`W`](diepint::W)."]
pub type DIEPINT = crate::Reg<diepint::DIEPINT_SPEC>;
#[doc = ""]
pub mod diepint;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dieptsiz::R), [`W`](dieptsiz::W)."]
pub type DIEPTSIZ = crate::Reg<dieptsiz::DIEPTSIZ_SPEC>;
#[doc = ""]
pub mod dieptsiz;
#[doc = "Read-write, reset value `0`. Fields: [`R`](diepdma::R), [`W`](diepdma::W)."]
pub type DIEPDMA = crate::Reg<diepdma::DIEPDMA_SPEC>;
#[doc = ""]
pub mod diepdma;
#[doc = "Read-only, reset value `0`. Fields: [`R`](diepdmab::R)."]
pub type DIEPDMAB = crate::Reg<diepdmab::DIEPDMAB_SPEC>;
#[doc = ""]
pub mod diepdmab;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dtxfsts::R)."]
pub type DTXFSTS = crate::Reg<dtxfsts::DTXFSTS_SPEC>;
#[doc = ""]
pub mod dtxfsts;
