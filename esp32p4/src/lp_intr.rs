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
    #[doc = "0x00 - need_des"]
    #[inline(always)]
    pub const fn sw_int_raw(self) -> SW_INT_RAW {
        unsafe { <SW_INT_RAW>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn sw_int_st(self) -> SW_INT_ST {
        unsafe { <SW_INT_ST>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn sw_int_ena(self) -> SW_INT_ENA {
        unsafe { <SW_INT_ENA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn sw_int_clr(self) -> SW_INT_CLR {
        unsafe { <SW_INT_CLR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](sw_int_raw::R), [`W`](sw_int_raw::W)."]
pub type SW_INT_RAW = crate::Reg<sw_int_raw::SW_INT_RAW_SPEC>;
#[doc = "need_des"]
pub mod sw_int_raw;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](sw_int_st::R)."]
pub type SW_INT_ST = crate::Reg<sw_int_st::SW_INT_ST_SPEC>;
#[doc = "need_des"]
pub mod sw_int_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](sw_int_ena::R), [`W`](sw_int_ena::W)."]
pub type SW_INT_ENA = crate::Reg<sw_int_ena::SW_INT_ENA_SPEC>;
#[doc = "need_des"]
pub mod sw_int_ena;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](sw_int_clr::W)."]
pub type SW_INT_CLR = crate::Reg<sw_int_clr::SW_INT_CLR_SPEC>;
#[doc = "need_des"]
pub mod sw_int_clr;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "need_des"]
pub mod status;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
