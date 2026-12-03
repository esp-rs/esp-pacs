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
    pub const fn dummy(self) -> DUMMY {
        unsafe { <DUMMY>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](dummy::R), [`W`](dummy::W)."]
pub type DUMMY = crate::Reg<dummy::DUMMY_SPEC>;
#[doc = ""]
pub mod dummy;
