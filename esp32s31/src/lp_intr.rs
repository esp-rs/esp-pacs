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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn sw_int_raw(self) -> SW_INT_RAW {
        unsafe { <SW_INT_RAW>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn sw_int_st(self) -> SW_INT_ST {
        unsafe { <SW_INT_ST>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn sw_int_ena(self) -> SW_INT_ENA {
        unsafe { <SW_INT_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn sw_int_clr(self) -> SW_INT_CLR {
        unsafe { <SW_INT_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn enable(self) -> ENABLE {
        unsafe { <ENABLE>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x3fc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](sw_int_raw::R), [`W`](sw_int_raw::W)."]
pub type SW_INT_RAW = crate::Reg<sw_int_raw::SW_INT_RAW_SPEC>;
#[doc = ""]
pub mod sw_int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sw_int_st::R)."]
pub type SW_INT_ST = crate::Reg<sw_int_st::SW_INT_ST_SPEC>;
#[doc = ""]
pub mod sw_int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sw_int_ena::R), [`W`](sw_int_ena::W)."]
pub type SW_INT_ENA = crate::Reg<sw_int_ena::SW_INT_ENA_SPEC>;
#[doc = ""]
pub mod sw_int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sw_int_clr::W)."]
pub type SW_INT_CLR = crate::Reg<sw_int_clr::SW_INT_CLR_SPEC>;
#[doc = ""]
pub mod sw_int_clr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = ""]
pub mod status;
#[doc = "Read-write, reset value `0xffff_fffc`. Fields: [`R`](enable::R), [`W`](enable::W)."]
pub type ENABLE = crate::Reg<enable::ENABLE_SPEC>;
#[doc = ""]
pub mod enable;
#[doc = "Read-write, reset value `0x0250_4030`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = ""]
pub mod date;
