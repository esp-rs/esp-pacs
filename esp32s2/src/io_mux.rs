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
    #[doc = "0x00 - Clock output configuration register"]
    #[inline(always)]
    pub const fn pin_ctrl(self) -> PIN_CTRL {
        unsafe { <PIN_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04..0xc0 - Configuration register for pin GPIO%s"]
    #[inline(always)]
    pub const fn gpio(self, n: usize) -> GPIO {
        #[allow(clippy::no_effect)]
        [(); 47][n];
        unsafe { <GPIO>::from_ptr(self.ptr.wrapping_add(4 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0xc0 - Configuration register for pin GPIO%s"]
    #[inline(always)]
    pub fn gpio_iter(self) -> crate::ArrayIter<GPIO> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 4, 47) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Clock output configuration register\n\nRead-write, reset value `0x27ff`. Fields: [`R`](pin_ctrl::R), [`W`](pin_ctrl::W)."]
pub type PIN_CTRL = crate::Reg<pin_ctrl::PIN_CTRL_SPEC>;
#[doc = "Clock output configuration register"]
pub mod pin_ctrl;
#[doc = "Configuration register for pin GPIO%s\n\nRead-write, reset value `0x0b00`. Fields: [`R`](gpio::R), [`W`](gpio::W)."]
pub type GPIO = crate::Reg<gpio::GPIO_SPEC>;
#[doc = "Configuration register for pin GPIO%s"]
pub mod gpio;
pub use crate::aes::{date, DATE};
