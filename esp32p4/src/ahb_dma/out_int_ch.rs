#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster OUT_INT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?"]
pub struct OUT_INT_CH {
    ptr: *mut u8,
}
unsafe impl Send for OUT_INT_CH {}
unsafe impl crate::FromPtr for OUT_INT_CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl OUT_INT_CH {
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
    #[doc = "0x00 - //Raw interrupt status of TX channel 0"]
    #[inline(always)]
    pub const fn raw(self) -> RAW {
        unsafe { <RAW>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Masked interrupt status of TX channel 0"]
    #[inline(always)]
    pub const fn st(self) -> ST {
        unsafe { <ST>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Interrupt enable bits of TX channel 0"]
    #[inline(always)]
    pub const fn ena(self) -> ENA {
        unsafe { <ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Interrupt clear bits of TX channel 0"]
    #[inline(always)]
    pub const fn clr(self) -> CLR {
        unsafe { <CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
}
#[doc = "//Raw interrupt status of TX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](raw::R), [`W`](raw::W)."]
pub type RAW = crate::Reg<raw::RAW_SPEC>;
#[doc = "//Raw interrupt status of TX channel 0"]
pub mod raw;
#[doc = "Masked interrupt status of TX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](st::R)."]
pub type ST = crate::Reg<st::ST_SPEC>;
#[doc = "Masked interrupt status of TX channel 0"]
pub mod st;
#[doc = "Interrupt enable bits of TX channel 0\n\nRead-write, reset value `0`. Fields: [`R`](ena::R), [`W`](ena::W)."]
pub type ENA = crate::Reg<ena::ENA_SPEC>;
#[doc = "Interrupt enable bits of TX channel 0"]
pub mod ena;
#[doc = "Interrupt clear bits of TX channel 0\n\nWrite-only, reset value `0`. Fields: [`W`](clr::W)."]
pub type CLR = crate::Reg<clr::CLR_SPEC>;
#[doc = "Interrupt clear bits of TX channel 0"]
pub mod clr;
