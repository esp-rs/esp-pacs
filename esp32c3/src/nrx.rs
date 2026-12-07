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
    #[doc = "0xd4 - NRX Power Down Control Register"]
    #[inline(always)]
    pub const fn nrxpd_ctrl(self) -> NRXPD_CTRL {
        unsafe { <NRXPD_CTRL>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
}
#[doc = "NRX Power Down Control Register\n\nRead-write, reset value `0`. Fields: [`R`](nrxpd_ctrl::R), [`W`](nrxpd_ctrl::W)."]
pub type NRXPD_CTRL = crate::Reg<nrxpd_ctrl::NRXPD_CTRL_SPEC>;
#[doc = "NRX Power Down Control Register"]
pub mod nrxpd_ctrl;
