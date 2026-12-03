#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster TRGT%s, containing TARGET?_HI, TARGET?_LO"]
pub struct TRGT {
    ptr: *mut u8,
}
unsafe impl Send for TRGT {}
unsafe impl crate::FromPtr for TRGT {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl TRGT {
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
    #[doc = "0x00 - Alarm value to be loaded to COMP0, high 20 bits"]
    #[inline(always)]
    pub const fn hi(self) -> HI {
        unsafe { <HI>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Alarm value to be loaded to COMP0, low 32 bits"]
    #[inline(always)]
    pub const fn lo(self) -> LO {
        unsafe { <LO>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "Alarm value to be loaded to COMP0, high 20 bits\n\nRead-write, reset value `0`. Fields: [`R`](hi::R), [`W`](hi::W)."]
pub type HI = crate::Reg<hi::HI_SPEC>;
#[doc = "Alarm value to be loaded to COMP0, high 20 bits"]
pub mod hi;
#[doc = "Alarm value to be loaded to COMP0, low 32 bits\n\nRead-write, reset value `0`. Fields: [`R`](lo::R), [`W`](lo::W)."]
pub type LO = crate::Reg<lo::LO_SPEC>;
#[doc = "Alarm value to be loaded to COMP0, low 32 bits"]
pub mod lo;
