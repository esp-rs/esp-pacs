#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster M%s, containing M?_STATUS, M?_STATUS_CLR, M?_EXCEPTION_INFO0, M?_EXCEPTION_INFO1"]
pub struct M {
    ptr: *mut u8,
}
unsafe impl Send for M {}
unsafe impl crate::FromPtr for M {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl M {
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
    #[doc = "0x00 - LP_APM_CTRL M0 status register"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - LP_APM_CTRL M0 status clear register"]
    #[inline(always)]
    pub const fn status_clr(self) -> STATUS_CLR {
        unsafe { <STATUS_CLR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - LP_APM_CTRL M0 exception information register"]
    #[inline(always)]
    pub const fn exception_info0(self) -> EXCEPTION_INFO0 {
        unsafe { <EXCEPTION_INFO0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - LP_APM_CTRL M0 exception information register"]
    #[inline(always)]
    pub const fn exception_info1(self) -> EXCEPTION_INFO1 {
        unsafe { <EXCEPTION_INFO1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
}
#[doc = "LP_APM_CTRL M0 status register\n\nRead-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "LP_APM_CTRL M0 status register"]
pub mod status;
#[doc = "LP_APM_CTRL M0 status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](status_clr::W)."]
pub type STATUS_CLR = crate::Reg<status_clr::STATUS_CLR_SPEC>;
#[doc = "LP_APM_CTRL M0 status clear register"]
pub mod status_clr;
#[doc = "LP_APM_CTRL M0 exception information register\n\nRead-only, reset value `0`. Fields: [`R`](exception_info0::R)."]
pub type EXCEPTION_INFO0 = crate::Reg<exception_info0::EXCEPTION_INFO0_SPEC>;
#[doc = "LP_APM_CTRL M0 exception information register"]
pub mod exception_info0;
#[doc = "LP_APM_CTRL M0 exception information register\n\nRead-only, reset value `0`. Fields: [`R`](exception_info1::R)."]
pub type EXCEPTION_INFO1 = crate::Reg<exception_info1::EXCEPTION_INFO1_SPEC>;
#[doc = "LP_APM_CTRL M0 exception information register"]
pub mod exception_info1;
