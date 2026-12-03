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
    #[doc = "0x00 - ANA_CONF0 register"]
    #[inline(always)]
    pub const fn ana_conf0(self) -> ANA_CONF0 {
        unsafe { <ANA_CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - ANA_CONFIG register"]
    #[inline(always)]
    pub const fn ana_config(self) -> ANA_CONFIG {
        unsafe { <ANA_CONFIG>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - ANA_CONFIG2 register"]
    #[inline(always)]
    pub const fn ana_config2(self) -> ANA_CONFIG2 {
        unsafe { <ANA_CONFIG2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
}
#[doc = "ANA_CONF0 register\n\nRead-write, reset value `0`. Fields: [`R`](ana_conf0::R), [`W`](ana_conf0::W)."]
pub type ANA_CONF0 = crate::Reg<ana_conf0::ANA_CONF0_SPEC>;
#[doc = "ANA_CONF0 register"]
pub mod ana_conf0;
#[doc = "ANA_CONFIG register\n\nRead-write, reset value `0`. Fields: [`R`](ana_config::R), [`W`](ana_config::W)."]
pub type ANA_CONFIG = crate::Reg<ana_config::ANA_CONFIG_SPEC>;
#[doc = "ANA_CONFIG register"]
pub mod ana_config;
#[doc = "ANA_CONFIG2 register\n\nRead-write, reset value `0`. Fields: [`R`](ana_config2::R), [`W`](ana_config2::W)."]
pub type ANA_CONFIG2 = crate::Reg<ana_config2::ANA_CONFIG2_SPEC>;
#[doc = "ANA_CONFIG2 register"]
pub mod ana_config2;
