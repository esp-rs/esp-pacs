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
    #[doc = "0x90 - FE General Control Register"]
    #[inline(always)]
    pub const fn gen_ctrl(self) -> GEN_CTRL {
        unsafe { <GEN_CTRL>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
}
#[doc = "FE General Control Register\n\nRead-write, reset value `0`. Fields: [`R`](gen_ctrl::R), [`W`](gen_ctrl::W)."]
pub type GEN_CTRL = crate::Reg<gen_ctrl::GEN_CTRL_SPEC>;
#[doc = "FE General Control Register"]
pub mod gen_ctrl;
