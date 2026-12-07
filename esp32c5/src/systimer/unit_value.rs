#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster UNIT%s_VALUE, containing UNIT?_VALUE_HI, UNIT?_VALUE_LO"]
pub struct UNIT_VALUE {
    ptr: *mut u8,
}
unsafe impl Send for UNIT_VALUE {}
unsafe impl crate::FromPtr for UNIT_VALUE {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl UNIT_VALUE {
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
    #[doc = "0x00 - system timer unit0 value high register"]
    #[inline(always)]
    pub const fn hi(self) -> HI {
        unsafe { <HI>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - system timer unit0 value low register"]
    #[inline(always)]
    pub const fn lo(self) -> LO {
        unsafe { <LO>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "system timer unit0 value high register\n\nRead-only, reset value `0`. Fields: [`R`](hi::R)."]
pub type HI = crate::Reg<hi::HI_SPEC>;
#[doc = "system timer unit0 value high register"]
pub mod hi;
#[doc = "system timer unit0 value low register\n\nRead-only, reset value `0`. Fields: [`R`](lo::R)."]
pub type LO = crate::Reg<lo::LO_SPEC>;
#[doc = "system timer unit0 value low register"]
pub mod lo;
