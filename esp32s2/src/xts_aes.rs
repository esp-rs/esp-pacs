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
    #[doc = "0x100..0x140 - Plaintext register %s"]
    #[inline(always)]
    pub const fn plain_(self, n: usize) -> PLAIN_ {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <PLAIN_>::from_ptr(self.ptr.wrapping_add(256 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x140 - Plaintext register %s"]
    #[inline(always)]
    pub fn plain__iter(self) -> crate::ArrayIter<PLAIN_> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 4, 16) }
    }
    #[doc = "0x140 - Configures the size of target memory space"]
    #[inline(always)]
    pub const fn linesize(self) -> LINESIZE {
        unsafe { <LINESIZE>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - Configures the type of the external memory"]
    #[inline(always)]
    pub const fn destination(self) -> DESTINATION {
        unsafe { <DESTINATION>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - Physical address"]
    #[inline(always)]
    pub const fn physical_address(self) -> PHYSICAL_ADDRESS {
        unsafe { <PHYSICAL_ADDRESS>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - Activates AES algorithm"]
    #[inline(always)]
    pub const fn trigger(self) -> TRIGGER {
        unsafe { <TRIGGER>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - Release control"]
    #[inline(always)]
    pub const fn release(self) -> RELEASE {
        unsafe { <RELEASE>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - Destroys control"]
    #[inline(always)]
    pub const fn destroy(self) -> DESTROY {
        unsafe { <DESTROY>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - Status register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
}
#[doc = "Plaintext register %s\n\nRead-write, reset value `0`. Fields: [`R`](plain_::R), [`W`](plain_::W)."]
pub type PLAIN_ = crate::Reg<plain_::PLAIN__SPEC>;
#[doc = "Plaintext register %s"]
pub mod plain_;
#[doc = "Configures the size of target memory space\n\nRead-write, reset value `0`. Fields: [`R`](linesize::R), [`W`](linesize::W)."]
pub type LINESIZE = crate::Reg<linesize::LINESIZE_SPEC>;
#[doc = "Configures the size of target memory space"]
pub mod linesize;
#[doc = "Configures the type of the external memory\n\nRead-write, reset value `0`. Fields: [`R`](destination::R), [`W`](destination::W)."]
pub type DESTINATION = crate::Reg<destination::DESTINATION_SPEC>;
#[doc = "Configures the type of the external memory"]
pub mod destination;
#[doc = "Physical address\n\nRead-write, reset value `0`. Fields: [`R`](physical_address::R), [`W`](physical_address::W)."]
pub type PHYSICAL_ADDRESS = crate::Reg<physical_address::PHYSICAL_ADDRESS_SPEC>;
#[doc = "Physical address"]
pub mod physical_address;
#[doc = "Activates AES algorithm\n\nWrite-only, reset value `0`. Fields: [`W`](trigger::W)."]
pub type TRIGGER = crate::Reg<trigger::TRIGGER_SPEC>;
#[doc = "Activates AES algorithm"]
pub mod trigger;
#[doc = "Release control\n\nWrite-only, reset value `0`. Fields: [`W`](release::W)."]
pub type RELEASE = crate::Reg<release::RELEASE_SPEC>;
#[doc = "Release control"]
pub mod release;
#[doc = "Destroys control\n\nWrite-only, reset value `0`. Fields: [`W`](destroy::W)."]
pub type DESTROY = crate::Reg<destroy::DESTROY_SPEC>;
#[doc = "Destroys control"]
pub mod destroy;
#[doc = "Status register\n\nRead-only, reset value `0`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "Status register"]
pub mod state;
pub use crate::aes::{date, DATE};
