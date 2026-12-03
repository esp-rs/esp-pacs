#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster REAL_TARGET%s, containing REAL_TARGET?_LO, REAL_TARGET?_HI"]
pub struct REAL_TARGET {
    ptr: *mut u8,
}
unsafe impl Send for REAL_TARGET {}
unsafe impl crate::FromPtr for REAL_TARGET {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl REAL_TARGET {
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
    #[doc = "0x00 - Actual target value of COMP0, low 32 bits"]
    #[inline(always)]
    pub const fn lo(self) -> LO {
        unsafe { <LO>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Actual target value of COMP0, high 20 bits"]
    #[inline(always)]
    pub const fn hi(self) -> HI {
        unsafe { <HI>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "Actual target value of COMP0, low 32 bits\n\nRead-only, reset value `0`. Fields: [`R`](lo::R)."]
pub type LO = crate::Reg<lo::LO_SPEC>;
#[doc = "Actual target value of COMP0, low 32 bits"]
pub mod lo;
#[doc = "Actual target value of COMP0, high 20 bits\n\nRead-only, reset value `0`. Fields: [`R`](hi::R)."]
pub type HI = crate::Reg<hi::HI_SPEC>;
#[doc = "Actual target value of COMP0, high 20 bits"]
pub mod hi;
