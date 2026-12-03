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
    #[doc = "0x04..0xe0 - IO_MUX Control Register"]
    #[inline(always)]
    pub const fn gpio(self, n: usize) -> GPIO {
        #[allow(clippy::no_effect)]
        [(); 55][n];
        unsafe { <GPIO>::from_ptr(self.ptr.wrapping_add(4 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0xe0 - IO_MUX Control Register"]
    #[inline(always)]
    pub fn gpio_iter(self) -> crate::ArrayIter<GPIO> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 4, 55) }
    }
    #[doc = "0x104 - iomux version"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
}
#[doc = "IO_MUX Control Register\n\nRead-write, reset value `0`. Fields: [`R`](gpio::R), [`W`](gpio::W)."]
pub type GPIO = crate::Reg<gpio::GPIO_SPEC>;
#[doc = "IO_MUX Control Register"]
pub mod gpio;
#[doc = "iomux version\n\nRead-write, reset value `0x0020_1222`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "iomux version"]
pub mod date;
