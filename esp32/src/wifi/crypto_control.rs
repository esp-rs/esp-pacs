#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Control registers for hardware crypto"]
pub struct CRYPTO_CONTROL {
    ptr: *mut u8,
}
unsafe impl Send for CRYPTO_CONTROL {}
unsafe impl crate::FromPtr for CRYPTO_CONTROL {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CRYPTO_CONTROL {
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
    #[doc = "0x00..0x10 - Control over cryptographic parameters for a specific interface"]
    #[inline(always)]
    pub const fn interface_crypto_control(self, n: usize) -> INTERFACE_CRYPTO_CONTROL {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <INTERFACE_CRYPTO_CONTROL>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x10 - Control over cryptographic parameters for a specific interface"]
    #[inline(always)]
    pub fn interface_crypto_control_iter(self) -> crate::ArrayIter<INTERFACE_CRYPTO_CONTROL> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 4) }
    }
    #[doc = "0x10 - Control over the whole crypto unit"]
    #[inline(always)]
    pub const fn general_crypto_control(self) -> GENERAL_CRYPTO_CONTROL {
        unsafe { <GENERAL_CRYPTO_CONTROL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - State of cryptographic key slots"]
    #[inline(always)]
    pub const fn crypto_key_slot_state(self) -> CRYPTO_KEY_SLOT_STATE {
        unsafe { <CRYPTO_KEY_SLOT_STATE>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
}
#[doc = "Control over cryptographic parameters for a specific interface\n\nRead-write, reset value `0`. Fields: [`R`](interface_crypto_control::R), [`W`](interface_crypto_control::W)."]
pub type INTERFACE_CRYPTO_CONTROL =
    crate::Reg<interface_crypto_control::INTERFACE_CRYPTO_CONTROL_SPEC>;
#[doc = "Control over cryptographic parameters for a specific interface"]
pub mod interface_crypto_control;
#[doc = "Control over the whole crypto unit\n\nRead-write, reset value `0`. Fields: [`R`](general_crypto_control::R), [`W`](general_crypto_control::W)."]
pub type GENERAL_CRYPTO_CONTROL = crate::Reg<general_crypto_control::GENERAL_CRYPTO_CONTROL_SPEC>;
#[doc = "Control over the whole crypto unit"]
pub mod general_crypto_control;
#[doc = "State of cryptographic key slots\n\nRead-write, reset value `0`. Fields: [`R`](crypto_key_slot_state::R), [`W`](crypto_key_slot_state::W)."]
pub type CRYPTO_KEY_SLOT_STATE = crate::Reg<crypto_key_slot_state::CRYPTO_KEY_SLOT_STATE_SPEC>;
#[doc = "State of cryptographic key slots"]
pub mod crypto_key_slot_state;
