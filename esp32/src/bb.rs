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
    #[doc = "0x54 - Baseband control register"]
    #[inline(always)]
    pub const fn bbpd_ctrl(self) -> BBPD_CTRL {
        unsafe { <BBPD_CTRL>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
}
#[doc = "Baseband control register\n\nRead-write, reset value `0`. Fields: [`R`](bbpd_ctrl::R), [`W`](bbpd_ctrl::W)."]
pub type BBPD_CTRL = crate::Reg<bbpd_ctrl::BBPD_CTRL_SPEC>;
#[doc = "Baseband control register"]
pub mod bbpd_ctrl;
