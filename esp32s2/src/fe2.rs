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
    #[doc = "0xf0 - FE2 TX Interpolation Control Register"]
    #[inline(always)]
    pub const fn tx_interp_ctrl(self) -> TX_INTERP_CTRL {
        unsafe { <TX_INTERP_CTRL>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
}
#[doc = "FE2 TX Interpolation Control Register\n\nRead-write, reset value `0`. Fields: [`R`](tx_interp_ctrl::R), [`W`](tx_interp_ctrl::W)."]
pub type TX_INTERP_CTRL = crate::Reg<tx_interp_ctrl::TX_INTERP_CTRL_SPEC>;
#[doc = "FE2 TX Interpolation Control Register"]
pub mod tx_interp_ctrl;
