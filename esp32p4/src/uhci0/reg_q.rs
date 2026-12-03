#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster REG_Q%s, containing REG_Q?_WORD0, REG_Q?_WORD1"]
pub struct REG_Q {
    ptr: *mut u8,
}
unsafe impl Send for REG_Q {}
unsafe impl crate::FromPtr for REG_Q {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl REG_Q {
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
    #[doc = "0x00 - UHCI Q0_WORD0 Quick Send Register"]
    #[inline(always)]
    pub const fn word0(self) -> WORD0 {
        unsafe { <WORD0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - UHCI Q0_WORD1 Quick Send Register"]
    #[inline(always)]
    pub const fn word1(self) -> WORD1 {
        unsafe { <WORD1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "UHCI Q0_WORD0 Quick Send Register\n\nRead-write, reset value `0`. Fields: [`R`](word0::R), [`W`](word0::W)."]
pub type WORD0 = crate::Reg<word0::WORD0_SPEC>;
#[doc = "UHCI Q0_WORD0 Quick Send Register"]
pub mod word0;
#[doc = "UHCI Q0_WORD1 Quick Send Register\n\nRead-write, reset value `0`. Fields: [`R`](word1::R), [`W`](word1::W)."]
pub type WORD1 = crate::Reg<word1::WORD1_SPEC>;
#[doc = "UHCI Q0_WORD1 Quick Send Register"]
pub mod word1;
