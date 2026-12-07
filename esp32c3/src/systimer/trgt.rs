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
    #[doc = "0x00 - SYSTIMER_TARGET0_HI."]
    #[inline(always)]
    pub const fn hi(self) -> HI {
        unsafe { <HI>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - SYSTIMER_TARGET0_LO."]
    #[inline(always)]
    pub const fn lo(self) -> LO {
        unsafe { <LO>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "SYSTIMER_TARGET0_HI.\n\nRead-write, reset value `0`. Fields: [`R`](hi::R), [`W`](hi::W)."]
pub type HI = crate::Reg<hi::HI_SPEC>;
#[doc = "SYSTIMER_TARGET0_HI."]
pub mod hi;
#[doc = "SYSTIMER_TARGET0_LO.\n\nRead-write, reset value `0`. Fields: [`R`](lo::R), [`W`](lo::W)."]
pub type LO = crate::Reg<lo::LO_SPEC>;
#[doc = "SYSTIMER_TARGET0_LO."]
pub mod lo;
