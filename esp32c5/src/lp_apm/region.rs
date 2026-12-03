#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster REGION%s, containing REGION*_ADDR_START, REGION*_ADDR_END, REGION*_ATTR"]
pub struct REGION {
    ptr: *mut u8,
}
unsafe impl Send for REGION {}
unsafe impl crate::FromPtr for REGION {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl REGION {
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
    #[doc = "0x00 - Region address register"]
    #[inline(always)]
    pub const fn addr_start(self) -> ADDR_START {
        unsafe { <ADDR_START>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Region address register"]
    #[inline(always)]
    pub const fn addr_end(self) -> ADDR_END {
        unsafe { <ADDR_END>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Region access permissions configuration register"]
    #[inline(always)]
    pub const fn attr(self) -> ATTR {
        unsafe { <ATTR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
}
#[doc = "Region address register\n\nRead-write, reset value `0`. Fields: [`R`](addr_start::R), [`W`](addr_start::W)."]
pub type ADDR_START = crate::Reg<addr_start::ADDR_START_SPEC>;
#[doc = "Region address register"]
pub mod addr_start;
#[doc = "Region address register\n\nRead-write, reset value `0`. Fields: [`R`](addr_end::R), [`W`](addr_end::W)."]
pub type ADDR_END = crate::Reg<addr_end::ADDR_END_SPEC>;
#[doc = "Region address register"]
pub mod addr_end;
#[doc = "Region access permissions configuration register\n\nRead-write, reset value `0`. Fields: [`R`](attr::R), [`W`](attr::W)."]
pub type ATTR = crate::Reg<attr::ATTR_SPEC>;
#[doc = "Region access permissions configuration register"]
pub mod attr;
