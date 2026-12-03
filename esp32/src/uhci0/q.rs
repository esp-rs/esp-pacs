#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster Q%s, containing Q?_WORD0, Q?_WORD1"]
pub struct Q {
    ptr: *mut u8,
}
unsafe impl Send for Q {}
unsafe impl crate::FromPtr for Q {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl Q {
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
    pub const fn word0(self) -> WORD0 {
        unsafe { <WORD0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn word1(self) -> WORD1 {
        unsafe { <WORD1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](word0::R), [`W`](word0::W)."]
pub type WORD0 = crate::Reg<word0::WORD0_SPEC>;
#[doc = ""]
pub mod word0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](word1::R), [`W`](word1::W)."]
pub type WORD1 = crate::Reg<word1::WORD1_SPEC>;
#[doc = ""]
pub mod word1;
