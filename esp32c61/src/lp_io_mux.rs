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
    #[doc = "0x00..0x1c - LP IO MUX configuration register for LP_GPIO%s"]
    #[inline(always)]
    pub const fn gpio(self, n: usize) -> GPIO {
        #[allow(clippy::no_effect)]
        [(); 7][n];
        unsafe { <GPIO>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x1c - LP IO MUX configuration register for LP_GPIO%s"]
    #[inline(always)]
    pub fn gpio_iter(self) -> crate::ArrayIter<GPIO> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 7) }
    }
    #[doc = "0x1fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "LP IO MUX configuration register for LP_GPIO%s\n\nRead-write, reset value `0x0800`. Fields: [`R`](gpio::R), [`W`](gpio::W)."]
pub type GPIO = crate::Reg<gpio::GPIO_SPEC>;
#[doc = "LP IO MUX configuration register for LP_GPIO%s"]
pub mod gpio;
pub use crate::dma::{date, DATE};
