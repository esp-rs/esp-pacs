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
    #[doc = "0x00..0x40 - Plaintext register %s"]
    #[inline(always)]
    pub const fn plain_(self, n: usize) -> PLAIN_ {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <PLAIN_>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x40 - Plaintext register %s"]
    #[inline(always)]
    pub fn plain__iter(self) -> crate::ArrayIter<PLAIN_> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 16) }
    }
    #[doc = "0x40 - XTS-AES line-size register"]
    #[inline(always)]
    pub const fn linesize(self) -> LINESIZE {
        unsafe { <LINESIZE>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - XTS-AES destination register"]
    #[inline(always)]
    pub const fn destination(self) -> DESTINATION {
        unsafe { <DESTINATION>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - physical address"]
    #[inline(always)]
    pub const fn physical_address(self) -> PHYSICAL_ADDRESS {
        unsafe { <PHYSICAL_ADDRESS>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - XTS-AES trigger register"]
    #[inline(always)]
    pub const fn trigger(self) -> TRIGGER {
        unsafe { <TRIGGER>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - XTS-AES release control register"]
    #[inline(always)]
    pub const fn release(self) -> RELEASE {
        unsafe { <RELEASE>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - XTS-AES destroy control register"]
    #[inline(always)]
    pub const fn destroy(self) -> DESTROY {
        unsafe { <DESTROY>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - XTS-AES status register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - XTS-AES version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
}
#[doc = "Plaintext register %s\n\nRead-write, reset value `0`. Fields: [`R`](plain_::R), [`W`](plain_::W)."]
pub type PLAIN_ = crate::Reg<plain_::PLAIN__SPEC>;
#[doc = "Plaintext register %s"]
pub mod plain_;
#[doc = "XTS-AES line-size register\n\nRead-write, reset value `0`. Fields: [`R`](linesize::R), [`W`](linesize::W)."]
pub type LINESIZE = crate::Reg<linesize::LINESIZE_SPEC>;
#[doc = "XTS-AES line-size register"]
pub mod linesize;
#[doc = "XTS-AES destination register\n\nRead-write, reset value `0`. Fields: [`R`](destination::R), [`W`](destination::W)."]
pub type DESTINATION = crate::Reg<destination::DESTINATION_SPEC>;
#[doc = "XTS-AES destination register"]
pub mod destination;
#[doc = "physical address\n\nRead-write, reset value `0`. Fields: [`R`](physical_address::R), [`W`](physical_address::W)."]
pub type PHYSICAL_ADDRESS = crate::Reg<physical_address::PHYSICAL_ADDRESS_SPEC>;
#[doc = "physical address"]
pub mod physical_address;
#[doc = "XTS-AES trigger register\n\nWrite-only, reset value `0`. Fields: [`W`](trigger::W)."]
pub type TRIGGER = crate::Reg<trigger::TRIGGER_SPEC>;
#[doc = "XTS-AES trigger register"]
pub mod trigger;
#[doc = "XTS-AES release control register\n\nWrite-only, reset value `0`. Fields: [`W`](release::W)."]
pub type RELEASE = crate::Reg<release::RELEASE_SPEC>;
#[doc = "XTS-AES release control register"]
pub mod release;
#[doc = "XTS-AES destroy control register\n\nWrite-only, reset value `0`. Fields: [`W`](destroy::W)."]
pub type DESTROY = crate::Reg<destroy::DESTROY_SPEC>;
#[doc = "XTS-AES destroy control register"]
pub mod destroy;
#[doc = "XTS-AES status register\n\nRead-only, reset value `0`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "XTS-AES status register"]
pub mod state;
pub use crate::aes::{date, DATE};
