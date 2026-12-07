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
    #[doc = "0x00 - USB OTG Wrapper Configure Register"]
    #[inline(always)]
    pub const fn otg_conf(self) -> OTG_CONF {
        unsafe { <OTG_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - USB Internal PHY Testing Register"]
    #[inline(always)]
    pub const fn test_conf(self) -> TEST_CONF {
        unsafe { <TEST_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x3fc - Version Control Register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "USB OTG Wrapper Configure Register\n\nRead-write, reset value `0x001c_0000`. Fields: [`R`](otg_conf::R), [`W`](otg_conf::W)."]
pub type OTG_CONF = crate::Reg<otg_conf::OTG_CONF_SPEC>;
#[doc = "USB OTG Wrapper Configure Register"]
pub mod otg_conf;
#[doc = "USB Internal PHY Testing Register\n\nRead-write, reset value `0`. Fields: [`R`](test_conf::R), [`W`](test_conf::W)."]
pub type TEST_CONF = crate::Reg<test_conf::TEST_CONF_SPEC>;
#[doc = "USB Internal PHY Testing Register"]
pub mod test_conf;
pub use crate::aes::{date, DATE};
