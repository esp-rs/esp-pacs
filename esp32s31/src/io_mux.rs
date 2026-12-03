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
    #[doc = "0x00..0xfc - IO MUX configuration register for GPIO%s"]
    #[inline(always)]
    pub const fn gpio(self, n: usize) -> GPIO {
        #[allow(clippy::no_effect)]
        [(); 63][n];
        unsafe { <GPIO>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0xfc - IO MUX configuration register for GPIO%s"]
    #[inline(always)]
    pub fn gpio_iter(self) -> crate::ArrayIter<GPIO> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 63) }
    }
    #[doc = "0x1fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "IO MUX configuration register for GPIO%s\n\nRead-write, reset value `0x1800`. Fields: [`R`](gpio::R), [`W`](gpio::W)."]
pub type GPIO = crate::Reg<gpio::GPIO_SPEC>;
#[doc = "IO MUX configuration register for GPIO%s"]
pub mod gpio;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_2070`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
