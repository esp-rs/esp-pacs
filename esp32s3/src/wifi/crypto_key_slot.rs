#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cryptographic keys for MPDU encapsulation and decapsulation"]
pub struct CRYPTO_KEY_SLOT {
    ptr: *mut u8,
}
unsafe impl Send for CRYPTO_KEY_SLOT {}
unsafe impl crate::FromPtr for CRYPTO_KEY_SLOT {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CRYPTO_KEY_SLOT {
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
    #[doc = "0x00 - Lower four octets of the MAC address"]
    #[inline(always)]
    pub const fn addr_low(self) -> ADDR_LOW {
        unsafe { <ADDR_LOW>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Higher two octets of the MAC address and config bits"]
    #[inline(always)]
    pub const fn addr_high(self) -> ADDR_HIGH {
        unsafe { <ADDR_HIGH>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08..0x28 - Actual key data"]
    #[inline(always)]
    pub const fn key_value(self, n: usize) -> KEY_VALUE {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <KEY_VALUE>::from_ptr(self.ptr.wrapping_add(8 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x28 - Actual key data"]
    #[inline(always)]
    pub fn key_value_iter(self) -> crate::ArrayIter<KEY_VALUE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 4, 8) }
    }
}
#[doc = "Lower four octets of the MAC address\n\nRead-write, reset value `0`. Fields: [`R`](addr_low::R), [`W`](addr_low::W)."]
pub type ADDR_LOW = crate::Reg<addr_low::ADDR_LOW_SPEC>;
#[doc = "Lower four octets of the MAC address"]
pub mod addr_low;
#[doc = "Higher two octets of the MAC address and config bits\n\nRead-write, reset value `0`. Fields: [`R`](addr_high::R), [`W`](addr_high::W)."]
pub type ADDR_HIGH = crate::Reg<addr_high::ADDR_HIGH_SPEC>;
#[doc = "Higher two octets of the MAC address and config bits"]
pub mod addr_high;
#[doc = "Actual key data\n\nRead-write, reset value `0`. Fields: [`R`](key_value::R), [`W`](key_value::W)."]
pub type KEY_VALUE = crate::Reg<key_value::KEY_VALUE_SPEC>;
#[doc = "Actual key data"]
pub mod key_value;
