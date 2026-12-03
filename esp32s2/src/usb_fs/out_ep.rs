#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Device OUT endpoints 1-6"]
pub struct OUT_EP {
    ptr: *mut u8,
}
unsafe impl Send for OUT_EP {}
unsafe impl crate::FromPtr for OUT_EP {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl OUT_EP {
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
    pub const fn doepctl(self) -> DOEPCTL {
        unsafe { <DOEPCTL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn doepint(self) -> DOEPINT {
        unsafe { <DOEPINT>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn doeptsiz(self) -> DOEPTSIZ {
        unsafe { <DOEPTSIZ>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn doepdma(self) -> DOEPDMA {
        unsafe { <DOEPDMA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn doepdmab(self) -> DOEPDMAB {
        unsafe { <DOEPDMAB>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
}
#[doc = "Read-write, reset value `0x8000`. Fields: [`R`](doepctl::R), [`W`](doepctl::W)."]
pub type DOEPCTL = crate::Reg<doepctl::DOEPCTL_SPEC>;
#[doc = ""]
pub mod doepctl;
pub use crate::usb_fs::out_ep0::{doepint, DOEPINT};
#[doc = "Read-write, reset value `0`. Fields: [`R`](doeptsiz::R), [`W`](doeptsiz::W)."]
pub type DOEPTSIZ = crate::Reg<doeptsiz::DOEPTSIZ_SPEC>;
#[doc = ""]
pub mod doeptsiz;
pub use crate::usb_fs::out_ep0::{doepdma, doepdmab, DOEPDMA, DOEPDMAB};
