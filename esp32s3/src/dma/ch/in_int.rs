#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster IN_INT, containing IN_INT_RAW, IN_INT_ST, IN_INT_ENA, IN_INT_CLR"]
pub struct IN_INT {
    ptr: *mut u8,
}
unsafe impl Send for IN_INT {}
unsafe impl crate::FromPtr for IN_INT {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl IN_INT {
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
    #[doc = "0x00 - Raw status interrupt of Rx channel 0"]
    #[inline(always)]
    pub const fn raw(self) -> RAW {
        unsafe { <RAW>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Masked interrupt of Rx channel 0"]
    #[inline(always)]
    pub const fn st(self) -> ST {
        unsafe { <ST>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Interrupt enable bits of Rx channel 0"]
    #[inline(always)]
    pub const fn ena(self) -> ENA {
        unsafe { <ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Interrupt clear bits of Rx channel 0"]
    #[inline(always)]
    pub const fn clr(self) -> CLR {
        unsafe { <CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
}
#[doc = "Raw status interrupt of Rx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](raw::R), [`W`](raw::W)."]
pub type RAW = crate::Reg<raw::RAW_SPEC>;
#[doc = "Raw status interrupt of Rx channel 0"]
pub mod raw;
#[doc = "Masked interrupt of Rx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](st::R)."]
pub type ST = crate::Reg<st::ST_SPEC>;
#[doc = "Masked interrupt of Rx channel 0"]
pub mod st;
#[doc = "Interrupt enable bits of Rx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](ena::R), [`W`](ena::W)."]
pub type ENA = crate::Reg<ena::ENA_SPEC>;
#[doc = "Interrupt enable bits of Rx channel 0"]
pub mod ena;
#[doc = "Interrupt clear bits of Rx channel 0\n\nWrite-only, reset value `0`. Fields: [`W`](clr::W)."]
pub type CLR = crate::Reg<clr::CLR_SPEC>;
#[doc = "Interrupt clear bits of Rx channel 0"]
pub mod clr;
